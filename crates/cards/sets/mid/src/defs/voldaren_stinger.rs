use crate::helpers::*;
use crate::ids::VOLDAREN_STINGER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Voldaren Stinger: This creature has first strike as long as it's attacking.
// {2}{R}: This creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VOLDAREN_STINGER,
        "Voldaren Stinger",
        "{R}",
        &["Vampire", "Warrior"],
        1,
        1,
    )
    .with_ability(Ability::as_long_as(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::attached_self().attacking(),
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::FirstStrike)),
        },
    ))
    .with_ability(
        Ability::activated(vec![mana("{2}{R}")], vec![], Effect::pump_self(2, 0))
            .with_text("{2}{R}: This creature gets +2/+0 until end of turn."),
    )
}
