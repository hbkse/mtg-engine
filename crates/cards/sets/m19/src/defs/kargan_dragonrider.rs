use crate::ids::KARGAN_DRAGONRIDER;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Kargan Dragonrider: As long as you control a Dragon, this creature has flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KARGAN_DRAGONRIDER,
        "Kargan Dragonrider",
        "{1}{R}",
        &["Human", "Warrior"],
        2,
        2,
    )
    .with_ability(Ability::as_long_as(
        Condition::AmountAtLeast {
            amount: Amount::Aggregate {
                over: Objects::Matching(ObjectFilter::permanent().subtype("Dragon").you_control()),
                what: Aggregate::Count,
            },
            n: 1,
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Flying)),
        },
    ))
}
