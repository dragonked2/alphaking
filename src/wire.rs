use crate::expedition::{SilkAction, SilkView};
use crate::world::{Input, School, View};
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use sha2::Sha256;
use std::io::{self, BufRead, Read, Write};
use std::{
    fs::File,
    net::{IpAddr, SocketAddr, TcpStream},
    path::Path,
};

pub const VERSION: u32 = 27;
pub const DEFAULT_ADDR: &str = "127.0.0.1:4787";
pub const COMMAND_LIMIT: usize = 512;
pub const VIEW_LIMIT: usize = 65_536;
pub const PARTY_CAP: usize = 4;
pub const PARTY_INVITE_TICKS: u16 = 600;
pub const PARTY_RESULT_TICKS: u16 = 160;

/// Only the server assigns the sender (authenticated player id) and roster.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub enum PartyAction {
    Invite { target: u64 },
    Accept { leader: u64 },
    Decline { leader: u64 },
    Leave,
    Ready,
    Return,
    Start,
    Expedition(SilkAction),
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct PartyInvite {
    pub leader: u64,
    pub target: u64,
    pub ticks_left: u16,
}

/// Per-connection data. Names and schools remain available when the public
/// world hides expedition participants. No slot identities leave the server.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct PartyView {
    pub leader: Option<u64>,
    pub members: Vec<u64>,
    pub ready: Vec<u64>,
    pub running: bool,
    pub result_ticks: u16,
    pub names: Vec<(u64, String)>,
    pub schools: Vec<(u64, School)>,
    pub available: Vec<u64>,
    pub incoming: Option<PartyInvite>,
    pub outgoing: Option<PartyInvite>,
    pub notice: String,
    pub run: Option<SilkView>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum Command {
    Join {
        version: u32,
        name: String,
        school: School,
    },
    Invite {
        version: u32,
        slot: String,
        nonce: [u8; 32],
    },
    Authenticate {
        proof: [u8; 32],
    },
    Play {
        input: Input,
    },
    Chat {
        message: String,
    },
    Party {
        action: PartyAction,
    },
    Trade {
        action: crate::trade::TradeAction,
    },
    Guild {
        action: crate::guild::GuildAction,
    },
}
#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "type")]
#[allow(
    clippy::large_enum_variant,
    reason = "State is the normal per-frame payload; boxing it adds a heap allocation to every update for the sake of one-off handshake and error replies."
)]
pub enum Reply {
    Challenge { nonce: [u8; 32], proof: [u8; 32] },
    State { view: View },
    Error { message: String },
}

pub fn read_frame<T: DeserializeOwned>(input: &mut impl BufRead, limit: usize) -> io::Result<T> {
    let mut bytes = Vec::new();
    let n = input
        .take((limit + 1) as u64)
        .read_until(b'\n', &mut bytes)?;
    if n == 0 {
        return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "peer left"));
    }
    if n > limit || bytes.last() != Some(&b'\n') {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "invalid frame size or terminator",
        ));
    }
    serde_json::from_slice(&bytes).map_err(Into::into)
}
pub fn send_frame(output: &mut impl Write, value: &impl Serialize) -> io::Result<()> {
    let mut frame = serde_json::to_vec(value)?;
    frame.push(b'\n');
    output.write_all(&frame)
}

/// Invited play is not a secure transport. Use only a trusted and encrypted
/// private link. Reject wildcard, public and hostname destinations.
pub fn private_address(ip: IpAddr) -> bool {
    match ip.to_canonical() {
        IpAddr::V4(v4) => {
            v4.is_loopback()
                || v4.is_private()
                || v4.is_link_local()
                || matches!(v4.octets(), [100, 64..=127, _, _])
        }
        IpAddr::V6(v6) => v6.is_loopback() || v6.is_unique_local() || v6.is_unicast_link_local(),
    }
}

pub fn private_endpoint(address: &str) -> io::Result<SocketAddr> {
    address
        .parse::<SocketAddr>()
        .ok()
        .filter(|a| private_address(a.ip()))
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "Use a private or loopback IP:port.",
            )
        })
}

pub fn valid_slot(slot: &str) -> bool {
    let reserved = matches!(slot, "con" | "prn" | "aux" | "nul")
        || matches!(
            slot.as_bytes(),
            [b'c', b'o', b'm', b'0'..=b'9'] | [b'l', b'p', b't', b'0'..=b'9']
        );
    !reserved
        && slot.len() <= 24
        && slot.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
        && slot
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, b'_' | b'-'))
}

pub fn random_nonce() -> io::Result<[u8; 32]> {
    let mut nonce = [0; 32];
    getrandom::getrandom(&mut nonce)
        .map_err(|_| io::Error::other("System randomness unavailable."))?;
    Ok(nonce)
}

/// Treat the entire invite file as private. No Debug implementation or
/// environment variable is needed. Never put a key in a command or URL.
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Invite {
    pub slot: String,
    pub name: String,
    pub school: School,
    pub address: String,
    key: [u8; 32],
}

impl Invite {
    pub fn issue(slot: String, name: String, school: School, address: String) -> io::Result<Self> {
        let invite = Self {
            slot,
            name,
            school,
            address,
            key: random_nonce()?,
        };
        invite.validate()?;
        Ok(invite)
    }

    pub fn read(path: impl AsRef<Path>) -> io::Result<Self> {
        let mut bytes = Vec::new();
        File::open(path)?.take(4097).read_to_end(&mut bytes)?;
        if bytes.len() > 4096 {
            return Err(io::Error::other("Invite file exceeds 4 KiB."));
        }
        let invite: Self = serde_json::from_slice(&bytes)
            .map_err(|_| io::Error::other("Cannot read this invite."))?;
        invite.validate()?;
        Ok(invite)
    }

    pub fn validate(&self) -> io::Result<()> {
        if !valid_slot(&self.slot)
            || crate::world::safe_name(&self.name) != self.name
            || private_endpoint(&self.address)?.port() == 0
        {
            return Err(io::Error::other(
                "Invalid invite identity or private address.",
            ));
        }
        Ok(())
    }

    // Independent role tags bind both proofs to the same version, slot and
    // fresh pair of nonces. The HMAC crate verifies tags in constant time.
    fn mac(&self, role: &[u8], client: &[u8; 32], host: &[u8; 32]) -> Hmac<Sha256> {
        let mut mac = Hmac::<Sha256>::new_from_slice(&self.key).expect("32-byte key");
        mac.update(b"LanternVale/private-slot/");
        mac.update(role);
        mac.update(&VERSION.to_le_bytes());
        mac.update(self.slot.as_bytes());
        mac.update(client);
        mac.update(host);
        mac
    }

    pub fn challenge(&self, client: &[u8; 32], host: &[u8; 32]) -> Reply {
        Reply::Challenge {
            nonce: *host,
            proof: self
                .mac(b"host", client, host)
                .finalize()
                .into_bytes()
                .into(),
        }
    }

    pub fn accepts(&self, client: &[u8; 32], host: &[u8; 32], proof: &[u8; 32]) -> bool {
        self.mac(b"guest", client, host).verify_slice(proof).is_ok()
    }
}

/// Authenticate a private slot before reading the normal first State or
/// Error. This handshake does not encrypt or authenticate subsequent frames.
pub fn join_invited(
    stream: &mut TcpStream,
    reader: &mut impl BufRead,
    invite: &Invite,
) -> io::Result<()> {
    invite.validate()?;
    if stream.peer_addr()? != private_endpoint(&invite.address)? {
        return Err(io::Error::other(
            "Connect to the private address in the invite.",
        ));
    }
    let client = random_nonce()?;
    send_frame(
        stream,
        &Command::Invite {
            version: VERSION,
            slot: invite.slot.clone(),
            nonce: client,
        },
    )?;
    let (host, proof) = match read_frame(reader, COMMAND_LIMIT)? {
        Reply::Challenge { nonce, proof } => (nonce, proof),
        Reply::Error { message } => return Err(io::Error::other(message)),
        Reply::State { .. } => return Err(io::Error::other("Expected a private host challenge.")),
    };
    invite
        .mac(b"host", &client, &host)
        .verify_slice(&proof)
        .map_err(|_| io::Error::other("The host does not match your invite."))?;
    let proof = invite
        .mac(b"guest", &client, &host)
        .finalize()
        .into_bytes()
        .into();
    send_frame(stream, &Command::Authenticate { proof })
}
