use crate::helpers::*;
use crate::ids::FLATMAN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Flatman: Origami-Fu — {2}{G}: Switch Flatman's power and toughness until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FLATMAN, "Flatman", "{3}{G}", &["Mutant", "Hero"], 1, 10)
        .legendary()
        .with_ability(
            Ability::activated(
                vec![mana("{2}{G}")],
                vec![],
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::SwitchPowerToughness,
                ),
            )
            .with_text(
                "Origami-Fu — {2}{G}: Switch Flatman's power and toughness until end of turn.",
            ),
        )
}
