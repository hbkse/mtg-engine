use crate::helpers::*;
use crate::ids::NOVICE_KNIGHT;
use mtg_engine_core::ability::{Keyword::Defender, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Novice Knight: Defender (This creature can't attack.)
// As long as this creature is enchanted or equipped, it can attack as though it didn't have defender.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NOVICE_KNIGHT,
        "Novice Knight",
        "{W}",
        &["Human", "Knight"],
        2,
        3,
    )
    .with_keywords(&[Defender])
    .with_ability(self_static(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::creature().any_of(vec![
                ObjectFilter::creature().enchanted(true),
                ObjectFilter::creature().equipped(true),
            ]),
        },
        StaticAbility::AttackAsThoughNoDefender {
            filter: ObjectFilter::attached_self(),
        },
    ))
}
