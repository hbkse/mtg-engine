use crate::helpers::*;
use crate::ids::KVORT_CLASS_RAIDER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// K'Vort-Class Raider: During your turn, this Spacecraft and creatures you control have hexproof.
// Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 4+.)
// 4+ | Flying, menace, haste
pub fn card() -> CardDefinition {
    CardDefinition::artifact(KVORT_CLASS_RAIDER, "K'Vort-Class Raider", "{4}")
        .with_subtypes(&["Spacecraft"])
        .with_pt(5, 3)
        .with_ability(Ability::as_long_as(
            Condition::YourTurn,
            StaticAbility::GrantAbility {
                filter: ObjectFilter::permanent()
                    .any_of(vec![ObjectFilter::attached_self(), creatures_you_control()]),
                ability: Box::new(Ability::Keyword(Keyword::Hexproof)),
            },
        ))
        .with_ability(Ability::station())
        .station_symbol(
            4,
            vec![
                Ability::Keyword(Keyword::Flying),
                Ability::Keyword(Keyword::Menace),
                Ability::Keyword(Keyword::Haste),
            ],
            true,
        )
}
