use crate::ids::PROTEAN_RAIDER;
use mtg_engine_core::ability::{Ability, CopyExceptions, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Protean Raider: Raid — If you attacked this turn, you may have this creature enter as a copy of any creature on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PROTEAN_RAIDER,
        "Protean Raider",
        "{1}{U}{R}",
        &["Shapeshifter", "Pirate"],
        2,
        2,
    )
    // Rules 614.1c / 614.12: the raid condition is judged as it enters.
    .with_ability(Ability::as_long_as(
        Condition::you_attacked_this_turn(),
        StaticAbility::EntersAsCopy {
            of: ObjectFilter::creature(),
            except: CopyExceptions::default(),
            then: None,
        },
    ))
}
