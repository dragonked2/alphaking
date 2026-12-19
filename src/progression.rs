//! Player progression shared by the simulation, saves and client previews.
//! XP is a remainder within the current level, not lifetime experience.

pub const MAX_LEVEL: u8 = 100;
const LEGACY_CAP: u8 = 10;

/// Keep the original chapter curve through level 10. Thereafter add ten
/// per step instead of multiplying the cost of repeating the same encounters.
pub fn xp_needed(level: u8) -> Option<u32> {
    if !(1..MAX_LEVEL).contains(&level) {
        return None;
    }
    let chapter = u32::from(level.min(LEGACY_CAP));
    let veteran = u32::from(level.saturating_sub(LEGACY_CAP));
    Some(chapter * 100 + veteran * 10)
}

/// Spend whole levels, preserving any partial progress. At most 99 iterations
/// even for a saturated XP bank. Further wins still award loot and coins.
pub(crate) fn advance(mut level: u8, mut bank: u32) -> (u8, u32) {
    while let Some(cost) = xp_needed(level) {
        if bank < cost {
            return (level, bank);
        }
        bank -= cost;
        level += 1;
    }
    (level, 0)
}

/// Original schema-1 profiles continued to bank XP while at the former cap.
/// Only that one level may legally hold more than a complete level of XP.
pub(crate) fn restore(level: u8, xp: u32) -> Option<(u8, u32)> {
    match level {
        LEGACY_CAP => Some(advance(level, xp)),
        MAX_LEVEL if xp == 0 => Some((level, xp)),
        _ if xp_needed(level).is_some_and(|cost| xp < cost) => Some((level, xp)),
        _ => None,
    }
}

// Enemies do not gain levels with the player. After the introductory ten,
// +1 HP per level keeps every promotion meaningful; attacks improve in
// smaller steps so level 100 doesn't trivialize the entire boss roster.
fn growth(level: u8, chapter_step: u16, veteran_interval: u16) -> u16 {
    let chapter = u16::from(level.min(LEGACY_CAP));
    let veteran = u16::from(level.saturating_sub(LEGACY_CAP));
    chapter * chapter_step + veteran / veteran_interval
}

pub(crate) fn health_bonus(level: u8) -> u16 {
    // School base health already includes level one.
    growth(level, 14, 1).saturating_sub(14)
}

pub(crate) fn strike_bonus(level: u8) -> u16 {
    growth(level, 4, 5)
}

pub(crate) fn art_bonus(level: u8) -> u16 {
    growth(level, 5, 3)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{School, World};

    #[test]
    fn every_threshold_spends_the_exact_cost_and_keeps_remainders() {
        let mut total = 0;
        for level in 1..MAX_LEVEL {
            let cost = xp_needed(level).unwrap();
            if level <= LEGACY_CAP {
                assert_eq!(cost, u32::from(level) * 100);
                assert_eq!(health_bonus(level), u16::from(level - 1) * 14);
                assert_eq!(strike_bonus(level), u16::from(level) * 4);
                assert_eq!(art_bonus(level), u16::from(level) * 5);
            } else {
                assert_eq!(cost, xp_needed(level - 1).unwrap() + 10);
            }
            total += cost;
            assert_eq!(advance(1, total - 1), (level, cost - 1));
            assert_eq!(advance(1, total), (level + 1, 0));
            assert_eq!(
                advance(1, total + 1),
                (level + 1, u32::from(level + 1 < MAX_LEVEL))
            );
        }
        assert_eq!(total, 134_550);
        assert_eq!(xp_needed(MAX_LEVEL), None);
        assert_eq!(advance(1, u32::MAX), (MAX_LEVEL, 0));
        assert_eq!(advance(MAX_LEVEL, u32::MAX), (MAX_LEVEL, 0));
    }

    #[test]
    fn legacy_banked_xp_converts_once_and_survives_a_second_load() {
        let mut world = World::new();
        let id = world.join("Lan", School::JadeBlade).unwrap();
        let mut legacy = world.progress(id).unwrap();
        legacy.level = 10;
        legacy.xp = 1_000 + 1_010 + 45;
        legacy.coins = 223;
        let raw = serde_json::to_string(&legacy).unwrap();
        assert!(world.restore_progress(id, serde_json::from_str(&raw).unwrap()));
        let converted = world.progress(id).unwrap();
        assert_eq!(
            (converted.level, converted.xp, converted.coins),
            (12, 45, 223)
        );
        let saved = serde_json::to_string(&converted).unwrap();
        assert!(world.restore_progress(id, serde_json::from_str(&saved).unwrap()));
        assert_eq!(world.progress(id), Some(converted));
        legacy.xp = 130_050;
        assert!(world.restore_progress(id, legacy));
        let capped = world.progress(id).unwrap();
        assert_eq!((capped.level, capped.xp), (100, 0));
        assert!(world.restore_progress(id, capped.clone()));
        assert_eq!(world.progress(id), Some(capped));
    }

    #[test]
    fn bad_levels_and_impossible_remainders_fail_without_mutating_the_hero() {
        let mut world = World::new();
        let id = world.join("Mei", School::MistFan).unwrap();
        let clean = world.progress(id).unwrap();
        for (level, xp) in [
            (0, 0),
            (101, 0),
            (255, 3),
            (9, 900),
            (11, 1_010),
            (99, u32::MAX),
            (100, 1),
        ] {
            let mut bad = clean.clone();
            bad.level = level;
            bad.xp = xp;
            bad.coins = 300;
            assert!(!world.restore_progress(id, bad));
            assert_eq!(world.progress(id).as_ref(), Some(&clean));
        }
    }

    #[test]
    fn every_school_gains_power_but_the_world_does_not_scale_tenfold() {
        for school in School::ALL {
            let mut world = World::new();
            let id = world.join("Wei", school).unwrap();
            let mut save = world.progress(id).unwrap();
            let base = world.view(id).heroes.pop().unwrap();
            let mut rating = 0;
            for level in 1..=MAX_LEVEL {
                save.level = level;
                save.xp = xp_needed(level).map_or(0, |cost| cost - 1);
                assert!(world.restore_progress(id, save.clone()));
                assert_eq!(world.progress(id).as_ref(), Some(&save));
                let hero = world.view(id).heroes.pop().unwrap();
                assert!(hero.power_rating() > rating);
                rating = hero.power_rating();
                assert_eq!(hero.hp, hero.max_hp);
                if level == MAX_LEVEL {
                    assert_eq!(hero.max_hp, base.max_hp + 216);
                    assert_eq!(hero.strike_damage(1), base.strike_damage(1) + 54);
                    assert_eq!(hero.art_damage(), base.art_damage() + 75);
                }
            }
        }
    }
}
