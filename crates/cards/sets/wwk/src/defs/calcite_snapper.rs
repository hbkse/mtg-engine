use crate::helpers::*;
use crate::ids::CALCITE_SNAPPER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Calcite Snapper: Shroud (This creature can't be the target of spells or abilities.)
// Landfall — Whenever a land you control enters, you may switch this creature's power and toughness until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CALCITE_SNAPPER,
        "Calcite Snapper",
        "{1}{U}{U}",
        &["Turtle"],
        1,
        4,
    )
    .with_keywords(&[Keyword::Shroud])
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::SwitchPowerToughness,
                )),
            },
        )
        .with_text("Landfall — Whenever a land you control enters, you may switch this creature's power and toughness until end of turn."),
    )
}
