//! Local, no-save assessment of the same skills and wolf commands used
//! in the campaign. Objective credit is written by real world events.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum BondOutcome {
    #[default]
    Fighting,
    Paired,
    Unpaired,
    KnockedOut,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct BondTrial {
    pub engaged: bool,
    pub pounce_damage: u16,
    pub guard_damage: u16,
    pub outcome: BondOutcome,
    pub lane_foil: Option<usize>,
}

impl BondTrial {
    pub(crate) fn finish(&mut self) {
        if self.outcome == BondOutcome::Fighting {
            self.outcome = if self.pounce_damage > 0 && self.guard_damage > 0 {
                BondOutcome::Paired
            } else {
                BondOutcome::Unpaired
            };
        }
    }
}
