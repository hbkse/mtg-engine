use crate::helpers::*;
use crate::ids::FLUXCHARGER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Fluxcharger: Flying
// Whenever you cast an instant or sorcery spell, you may switch this creature's power and toughness until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FLUXCHARGER, "Fluxcharger", "{2}{U}{R}", &["Weird"], 1, 5).with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                you_cast_instant_or_sorcery(),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::until_end_of_turn(
                        Objects::This,
                        ContinuousEffectKind::SwitchPowerToughness,
                    )),
                },
            )
            .with_text("Whenever you cast an instant or sorcery spell, you may switch this creature's power and toughness until end of turn."),
        )
}
