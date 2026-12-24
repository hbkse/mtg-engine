use crate::helpers::*;
use crate::ids::FORERUNNER_OF_SLAUGHTER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Forerunner of Slaughter: Devoid (This card has no color.)
// {1}: Target colorless creature gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FORERUNNER_OF_SLAUGHTER,
        "Forerunner of Slaughter",
        "{B}{R}",
        &["Eldrazi", "Drone"],
        3,
        2,
    )
    .devoid()
    .with_ability(
        Ability::activated(
            vec![mana("{1}")],
            vec![TargetSpec::object(ObjectFilter::creature().colorless())],
            Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
        )
        .with_text("{1}: Target colorless creature gains haste until end of turn."),
    )
}
