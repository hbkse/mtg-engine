use crate::helpers::*;
use crate::ids::RUNE_BRAND_JUGGLER;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Rune-Brand Juggler: When this creature enters, suspect up to one target creature you control. (A suspected creature has menace and can't block.)
// {3}{B}{R}, Sacrifice a suspected creature: Target creature gets -5/-5 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RUNE_BRAND_JUGGLER,
        "Rune-Brand Juggler",
        "{B}{R}",
        &["Human", "Shaman"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creatures_you_control()).optional()],
            Effect::suspect(Objects::Target(0)),
        )
        .with_text("When this creature enters, suspect up to one target creature you control."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{3}{B}{R}"),
                Cost::SacrificeMatching(creatures_you_control().suspected(true)),
            ],
            vec![TargetSpec::creature()],
            Effect::pump(0, -5, -5),
        )
        .with_text("{3}{B}{R}, Sacrifice a suspected creature: Target creature gets -5/-5 until end of turn."),
    )
}
