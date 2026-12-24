use crate::helpers::*;
use crate::ids::LUNATIC_PANDORA;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Lunatic Pandora: {2}, {T}: Surveil 1.
// {6}, {T}, Sacrifice Lunatic Pandora: Destroy target nonland permanent.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(LUNATIC_PANDORA, "Lunatic Pandora", "{1}")
        .legendary()
        .with_ability(
            Ability::activated(vec![mana("{2}"), Cost::Tap], vec![], Effect::surveil(1))
                .with_text("{2}, {T}: Surveil 1."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{6}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::object(nonland_permanent())],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("{6}, {T}, Sacrifice Lunatic Pandora: Destroy target nonland permanent."),
        )
}
