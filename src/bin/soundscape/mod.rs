//! Play short diegetic cues on changes in authoritative state, not every
//! rendered frame. Never let a stale or repeated snapshot spam audio.
use super::art::motion::RUN_TOUCHDOWN;
use lantern_vale::{
    companion::FoxMove,
    expedition::SilkPhase,
    loot::LootGain,
    vault::Vault,
    works::WorkAction,
    world::{AttackKind, Effect, Quest, View},
};
#[cfg(not(target_os = "linux"))]
use macroquad::audio::{PlaySoundParams, Sound, load_sound_from_bytes, play_sound, stop_sound};

#[cfg(target_os = "linux")]
mod linux;

const CUES: [&[u8]; 16] = [
    include_bytes!("../../../assets/cues/strike.wav"),
    include_bytes!("../../../assets/cues/parry.wav"),
    include_bytes!("../../../assets/cues/impact.wav"),
    include_bytes!("../../../assets/cues/block.wav"),
    include_bytes!("../../../assets/cues/art.wav"),
    include_bytes!("../../../assets/cues/gate.wav"),
    include_bytes!("../../../assets/cues/clear.wav"),
    include_bytes!("../../../assets/cues/warning.wav"),
    include_bytes!("../../../assets/cues/step.wav"),
    include_bytes!("../../../assets/cues/exchange.wav"),
    include_bytes!("../../../assets/cues/vault_cross.wav"),
    include_bytes!("../../../assets/cues/vault_sweep.wav"),
    include_bytes!("../../../assets/cues/spoils.wav"),
    include_bytes!("../../../assets/cues/fox_guard.wav"),
    include_bytes!("../../../assets/cues/fox_mend.wav"),
    include_bytes!("../../../assets/cues/fox_ward.wav"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cue {
    Strike,
    Parry,
    Impact,
    Block,
    Art,
    Gate,
    Clear,
    Warning,
    Foot,
    Exchange,
    VaultCross,
    VaultSweep,
    Spoils,
    FoxGuard,
    FoxMend,
    FoxWard,
}

#[derive(Default)]
struct Sampler {
    effect: Option<Effect>,
    effect_ticks: u8,
    warning: Option<(usize, u8)>,
    phase: Option<SilkPhase>,
    silk_health: Option<u16>,
    silk_guard_hit: u8,
    silk_guard_stagger: u8,
    work_seq: Option<u64>,
    quest: Option<Quest>,
    vault: Option<Vault>,
    gain: Option<LootGain>,
    fox_clock: Option<Option<(FoxMove, u8)>>,
    fox_mend: Option<u16>,
}

fn restarted(previous: Option<(usize, u8)>, now: Option<(usize, u8)>) -> bool {
    now.is_some_and(|(id, tick)| previous.is_none_or(|(prev, age)| id != prev || tick > age))
}

/// The foot sound follows the same two support transitions as the rendered rig.
pub fn foot_plant(before: f32, after: f32, blend: f32) -> bool {
    if blend < 0.22 {
        return false;
    }
    let traveled = (after - before).rem_euclid(1.);
    [RUN_TOUCHDOWN, RUN_TOUCHDOWN + 0.5]
        .into_iter()
        .any(|plant| {
            let until_contact = (plant - before).rem_euclid(1.);
            until_contact > 0. && until_contact <= traveled
        })
}

impl Sampler {
    fn read(&mut self, view: Option<&View>, footstep: bool) -> [Option<Cue>; 3] {
        let Some(v) = view else {
            *self = Self::default();
            return [None; 3];
        };
        let Some(h) = v.heroes.iter().find(|h| h.id == v.own) else {
            return [None; 3];
        };
        let lit =
            matches!(self.quest.replace(h.quest), Some(Quest::Claim)) && h.quest == Quest::Complete;
        let ward = match (self.vault.replace(h.vault), h.vault) {
            (Some(Vault::Ward), Vault::Trial) => Some(Cue::Gate),
            (Some(Vault::Claim), Vault::Complete) => Some(Cue::Clear),
            _ => None,
        };
        let previous = std::mem::replace(&mut self.gain, h.loot_gain);
        let loot = h
            .loot_gain
            .is_some_and(|now| {
                previous.is_none_or(|old| {
                    now.kind != old.kind || now.count > old.count || now.ticks > old.ticks
                })
            })
            .then_some(Cue::Spoils);
        let before = self.work_seq.replace(h.works.seq());
        let work = h.works.receipts.last().and_then(|r| {
            before
                .filter(|seq| r.seq > *seq)
                .and_then(|_| match r.action {
                    WorkAction::Gather(_) => Some(Cue::Block),
                    WorkAction::Craft(_) | WorkAction::DeliverLantern => Some(Cue::Gate),
                    // World emits the existing Heal effect for a used compress.
                    WorkAction::UseCompress => None,
                    WorkAction::Barter { .. } => Some(Cue::Exchange),
                })
        });
        if let Some(run) = v.party.as_ref().and_then(|p| p.run.as_ref()) {
            let warning = run.warning.map(|w| (0, w.ticks));
            let change = if self.phase == Some(SilkPhase::Seals) && run.phase == SilkPhase::Defender
            {
                Some(Cue::Gate)
            } else if self.phase == Some(SilkPhase::Defender) && run.phase == SilkPhase::Victory {
                Some(Cue::Clear)
            } else if restarted(self.warning, warning) {
                Some(Cue::Warning)
            } else {
                None
            };
            let health = run.members.iter().find(|m| m.id == v.own).map(|m| m.hp);
            let action = if matches!((self.silk_health, health), (Some(old), Some(new)) if new < old)
            {
                Some(Cue::Impact)
            } else if run.stagger_ticks > self.silk_guard_stagger {
                Some(Cue::Parry)
            } else if run.hit_ticks > self.silk_guard_hit {
                Some(Cue::Strike)
            } else {
                None
            };
            self.silk_guard_hit = run.hit_ticks;
            self.silk_guard_stagger = run.stagger_ticks;
            self.silk_health = health;
            self.warning = warning;
            self.phase = Some(run.phase);
            return [change, action, None];
        }
        if self.phase.take().is_some() {
            self.warning = None;
            self.effect = None;
            self.effect_ticks = 0;
            self.silk_health = None;
            self.silk_guard_hit = 0;
            self.silk_guard_stagger = 0;
        }
        let warning = v
            .foes
            .iter()
            .filter(|f| f.boss || f.vault || f.wild || f.expedition)
            .filter_map(|f| f.telegraph.map(|w| (f.id, w)))
            .find(|(_, w)| {
                w.at.distance(h.at) < w.radius + 50.
                    && (!w.kind.is_vault() || h.vault == Vault::Trial)
            });
        let clock = warning.map(|(id, w)| (id, w.ticks));
        let alert = restarted(self.warning, clock).then(|| match warning.map(|(_, w)| w.kind) {
            Some(AttackKind::VaultCross) => Cue::VaultCross,
            Some(AttackKind::VaultSweep) => Cue::VaultSweep,
            _ => Cue::Warning,
        });
        self.warning = clock;
        let effect = if h.effect_ticks > 0
            && (h.effect != self.effect || h.effect_ticks > self.effect_ticks)
        {
            match h.effect {
                Some(Effect::Strike) => Some(Cue::Strike),
                Some(Effect::Art | Effect::SecondArt | Effect::Dash) => Some(Cue::Art),
                Some(Effect::Hurt) => Some(Cue::Impact),
                Some(Effect::Guard) => Some(Cue::Block),
                Some(Effect::Parry) => Some(Cue::Parry),
                Some(Effect::Heal) => Some(Cue::Gate),
                Some(Effect::Exchange) => None,
                None => None,
            }
        } else {
            None
        };
        self.effect = h.effect;
        self.effect_ticks = h.effect_ticks;
        let grounded = !matches!(
            h.effect.filter(|_| h.effect_ticks > 0),
            Some(Effect::Dash | Effect::Strike | Effect::Art | Effect::SecondArt)
        );
        let fox_clock = h
            .fox_move
            .map(|b| (b.kind, b.ticks))
            .filter(|(_, t)| *t > 0 && h.companion_active);
        let previous = self.fox_clock.replace(fox_clock);
        let fox_move = fox_clock
            .filter(|&(kind, ticks)| {
                previous.is_some_and(|old| old.is_none_or(|(k, t)| kind != k || ticks > t))
            })
            .and_then(|(kind, _)| match kind {
                FoxMove::Guard => Some(Cue::FoxGuard),
                FoxMove::Ward => Some(Cue::FoxWard),
                FoxMove::Pounce => None, // Windup can still miss.
            });
        let assist = u16::from(h.companion_assist_ticks);
        let fox_mend = self
            .fox_mend
            .replace(assist)
            .is_some_and(|before| assist > before && h.companion_active)
            .then_some(Cue::FoxMend);
        let foot = (footstep && grounded && effect.is_none()).then_some(Cue::Foot);
        [
            effect,
            alert,
            ward.or(lit.then_some(Cue::Clear))
                .or(work)
                .or(loot)
                .or(fox_move)
                .or(fox_mend)
                .or(foot),
        ]
    }
}

pub struct Soundscape {
    #[cfg(not(target_os = "linux"))]
    sounds: Vec<Sound>,
    #[cfg(target_os = "linux")]
    output: Option<linux::Output>,
    #[cfg(target_os = "linux")]
    attempted_device: bool,
    sampler: Sampler,
    #[cfg(not(target_os = "linux"))]
    muted: bool,
}

impl Soundscape {
    pub async fn load() -> Self {
        #[cfg(not(target_os = "linux"))]
        let sounds = {
            let mut sounds = Vec::with_capacity(CUES.len());
            for bytes in CUES {
                match load_sound_from_bytes(bytes).await {
                    Ok(cue) => sounds.push(cue),
                    Err(_) => {
                        sounds.clear();
                        break;
                    }
                }
            }
            sounds
        };
        Self {
            #[cfg(not(target_os = "linux"))]
            sounds,
            #[cfg(target_os = "linux")]
            output: None,
            #[cfg(target_os = "linux")]
            attempted_device: false,
            sampler: Sampler::default(),
            #[cfg(not(target_os = "linux"))]
            muted: false,
        }
    }

    pub fn tick(&mut self, view: Option<&View>, footstep: bool, mute: bool) {
        let cues = self.sampler.read(view, footstep);
        #[cfg(target_os = "linux")]
        {
            if !self.attempted_device && !mute && cues.iter().any(Option::is_some) {
                self.attempted_device = true;
                self.output = linux::Output::open();
            }
            if let Some(output) = &self.output {
                output.set_muted(mute);
                if !mute {
                    for cue in cues.into_iter().flatten() {
                        output.play(cue);
                    }
                }
            }
        }
        #[cfg(not(target_os = "linux"))]
        {
            if self.muted != mute && mute {
                for sound in &self.sounds {
                    stop_sound(sound);
                }
            }
            if !mute {
                for cue in cues.into_iter().flatten() {
                    if let Some(sound) = self.sounds.get(cue as usize) {
                        let volume = if cue == Cue::Foot { 0.32 } else { 0.60 };
                        play_sound(
                            sound,
                            PlaySoundParams {
                                looped: false,
                                volume,
                            },
                        );
                    }
                }
            }
            self.muted = mute;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lantern_vale::world::{School, World};

    #[test]
    fn warning_clock_restarts_only_on_new_windup_not_duplicate_snapshots() {
        assert!(restarted(None, Some((2, 24))));
        assert!(!restarted(Some((2, 24)), Some((2, 24))));
        assert!(!restarted(Some((2, 24)), Some((2, 12))));
        assert!(restarted(Some((2, 1)), Some((2, 24))));
        assert!(!restarted(Some((2, 1)), None));
    }
    #[test]
    fn cue_bytes_are_padded_wav_and_strikes_do_not_repeat_for_same_snapshot() {
        for wav in CUES {
            assert_eq!(&wav[0..4], b"RIFF");
            assert_eq!(&wav[8..12], b"WAVE");
            assert_eq!(u32::from_le_bytes(wav[24..28].try_into().unwrap()), 44_100);
            assert!(wav[46..].iter().any(|b| *b != 0));
        }
        let mut world = World::new();
        let id = world.join("Lan", School::JadeBlade).unwrap();
        let mut view = world.view(id);
        let mut sampler = Sampler::default();
        view.heroes[0].effect = Some(Effect::Strike);
        view.heroes[0].effect_ticks = 8;
        assert_eq!(sampler.read(Some(&view), false)[0], Some(Cue::Strike));
        assert_eq!(sampler.read(Some(&view), false)[0], None);
        view.heroes[0].effect_ticks = 7;
        assert_eq!(sampler.read(Some(&view), false)[0], None);
        view.heroes[0].effect_ticks = 8;
        assert_eq!(sampler.read(Some(&view), false)[0], Some(Cue::Strike));
    }
    #[test]
    fn fox_cues_only_follow_fresh_authoritative_mend_guard_or_ward() {
        use lantern_vale::companion::FoxBeat;
        let mut world = World::new();
        let id = world.join("Lan", School::JadeBlade).unwrap();
        let mut view = world.view(id);
        view.heroes[0].companion_active = true;
        let mut sampler = Sampler::default();
        assert_eq!(sampler.read(Some(&view), false)[2], None);
        let at = view.heroes[0].at;
        for (kind, cue) in [
            (FoxMove::Pounce, None),
            (FoxMove::Guard, Some(Cue::FoxGuard)),
            (FoxMove::Ward, Some(Cue::FoxWard)),
        ] {
            view.heroes[0].fox_move = Some(FoxBeat {
                kind,
                at,
                foe: None,
                ticks: 15,
            });
            assert_eq!(sampler.read(Some(&view), false)[2], cue);
            assert_eq!(sampler.read(Some(&view), false)[2], None);
        }
        view.heroes[0].companion_assist_ticks = 12;
        assert_eq!(sampler.read(Some(&view), false)[2], Some(Cue::FoxMend));
        assert_eq!(sampler.read(Some(&view), false)[2], None);
        assert_eq!(Sampler::default().read(Some(&view), false)[2], None);
    }

    #[test]
    fn reward_chime_follows_the_claim_transition_and_never_replays_on_restore() {
        let mut world = World::new();
        let id = world.join("Lan", School::JadeBlade).unwrap();
        let mut view = world.view(id);
        view.heroes[0].quest = Quest::Claim;
        let mut sampler = Sampler::default();
        assert_eq!(sampler.read(Some(&view), false)[2], None);
        view.heroes[0].quest = Quest::Complete;
        assert_eq!(sampler.read(Some(&view), false)[2], Some(Cue::Clear));
        assert_eq!(sampler.read(Some(&view), false)[2], None);
        assert_eq!(Sampler::default().read(Some(&view), false)[2], None);
    }

    #[test]
    fn ward_sounds_only_for_real_progress_and_distinguishes_the_two_warnings() {
        use lantern_vale::{
            vault::GUARDIAN,
            world::{Point, Telegraph},
        };
        let mut world = World::new();
        let id = world.join("Lan", School::JadeBlade).unwrap();
        world.awaken_vault();
        let mut view = world.view(id);
        let foe = view.foes.iter_mut().find(|f| f.vault).unwrap();
        let index = foe.id;
        foe.telegraph = Some(Telegraph {
            at: GUARDIAN,
            radius: 104.,
            kind: AttackKind::VaultCross,
            ticks: 24,
            initial: 24,
            direction: Some(Point::new(1., 0.)),
        });
        view.heroes[0].vault = Vault::Ward;
        view.heroes[0].at = GUARDIAN;
        let mut audio = Sampler::default();
        assert_eq!(audio.read(Some(&view), false), [None; 3]);
        view.heroes[0].vault = Vault::Trial;
        assert_eq!(
            audio.read(Some(&view), false),
            [None, Some(Cue::VaultCross), Some(Cue::Gate)]
        );
        assert_eq!(audio.read(Some(&view), false), [None; 3]);
        view.foes
            .iter_mut()
            .find(|f| f.id == index)
            .unwrap()
            .telegraph = None;
        audio.read(Some(&view), false);
        view.foes
            .iter_mut()
            .find(|f| f.id == index)
            .unwrap()
            .telegraph = Some(Telegraph {
            at: GUARDIAN,
            radius: 108.,
            kind: AttackKind::VaultSweep,
            ticks: 19,
            initial: 19,
            direction: Some(Point::new(1., 0.)),
        });
        assert_eq!(audio.read(Some(&view), false)[1], Some(Cue::VaultSweep));
        view.heroes[0].vault = Vault::Claim;
        assert_eq!(audio.read(Some(&view), false), [None; 3]);
        view.heroes[0].vault = Vault::Complete;
        assert_eq!(audio.read(Some(&view), false)[2], Some(Cue::Clear));
        assert_eq!(audio.read(Some(&view), false)[2], None);
    }

    #[test]
    fn one_loot_receipt_cannot_repeat_the_pickup_cue_each_frame() {
        use lantern_vale::loot::{LootGain, LootKind};
        let mut world = World::new();
        let id = world.join("Gatherer", School::MistFan).unwrap();
        let mut v = world.view(id);
        let mut audio = Sampler::default();
        v.heroes[0].loot_gain = Some(LootGain {
            kind: LootKind::RaiderIron,
            count: 1,
            ticks: 76,
        });
        assert_eq!(audio.read(Some(&v), false)[2], Some(Cue::Spoils));
        assert_eq!(audio.read(Some(&v), false)[2], None);
        v.heroes[0].loot_gain.as_mut().unwrap().ticks -= 1;
        assert_eq!(audio.read(Some(&v), false)[2], None);
        v.heroes[0].loot_gain.as_mut().unwrap().count += 1;
        assert_eq!(audio.read(Some(&v), false)[2], Some(Cue::Spoils));
    }

    #[test]
    fn steps_follow_rendered_plants_without_idle_or_repeat_cues() {
        assert!(foot_plant(0.02, 0.05, 1.));
        assert!(foot_plant(0.52, 0.55, 1.));
        assert!(foot_plant(0.98, 0.05, 1.));
        assert!(!foot_plant(0.2, 0.22, 1.));
        assert!(!foot_plant(0.55, 0.56, 1.));
        assert!(!foot_plant(0.98, 0.04, 1.));
        assert!(!foot_plant(0.52, 0.55, 0.1));
        assert!(!foot_plant(0.547, 0.547, 1.));
    }
    #[test]
    fn ground_contact_audio_does_not_play_over_an_existing_dash() {
        let mut world = World::new();
        let id = world.join("Lan", School::JadeBlade).unwrap();
        let mut view = world.view(id);
        let mut sampler = Sampler::default();
        assert_eq!(sampler.read(Some(&view), true)[2], Some(Cue::Foot));
        view.heroes[0].effect = Some(Effect::Dash);
        view.heroes[0].effect_ticks = 8;
        assert_eq!(
            sampler.read(Some(&view), true),
            [Some(Cue::Art), None, None]
        );
        assert_eq!(sampler.read(Some(&view), true), [None; 3]);
        view.heroes[0].effect_ticks = 0;
        assert_eq!(sampler.read(Some(&view), false), [None; 3]);
    }
}
