use crate::helpers::*;
use crate::ids::LUMARETS_FAVOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Lumaret's Favor: Infusion — When you cast this spell, copy it if you gained life this turn. You may choose new targets for the copy.
// Target creature gets +2/+4 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LUMARETS_FAVOR, "Lumaret's Favor", "{1}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::you_cast_this_spell(),
                vec![],
                Effect::when(
                    gained_life_this_turn(),
                    Effect::copy_spell(Objects::Triggering),
                ),
            )
            .with_text("Infusion — When you cast this spell, copy it if you gained life this turn. You may choose new targets for the copy."),
        )
        .spell(vec![TargetSpec::creature()], Effect::pump(0, 2, 4))
}
