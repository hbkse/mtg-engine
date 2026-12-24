use crate::helpers::*;
use crate::ids::BRINE_SHAMAN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Brine Shaman: {T}, Sacrifice a creature: Target creature gets +2/+2 until end of turn.
// {1}{U}{U}, Sacrifice a creature: Counter target creature spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRINE_SHAMAN,
        "Brine Shaman",
        "{1}{B}",
        &["Human", "Cleric", "Shaman"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::SacrificeMatching(creatures_you_control())],
            vec![TargetSpec::creature()],
            Effect::pump(Objects::Target(0), 2, 2),
        )
        .with_text("{T}, Sacrifice a creature: Target creature gets +2/+2 until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}{U}{U}"),
                Cost::SacrificeMatching(creatures_you_control()),
            ],
            vec![TargetSpec::creature_spell()],
            Effect::counter(0),
        )
        .with_text("{1}{U}{U}, Sacrifice a creature: Counter target creature spell."),
    )
}
