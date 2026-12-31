use crate::ids::SPLASH_PORTAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Splash Portal: Exile target creature you control, then return it to the battlefield under its owner's control. If that creature is a Bird, Frog, Otter, or Rat, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SPLASH_PORTAL, "Splash Portal", "{U}").spell(
        vec![TargetSpec::creature().you_control()],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)).named("exiled"),
            Effect::PutOntoBattlefield {
                what: Objects::named("exiled"),
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            }
            .named("entered"),
            Effect::when(
                Condition::Matches {
                    what: Objects::named("entered"),
                    filter: ObjectFilter::permanent()
                        .subtype("Bird")
                        .subtype("Frog")
                        .subtype("Otter")
                        .subtype("Rat"),
                },
                Effect::draw(1),
            ),
        ]),
    )
}
