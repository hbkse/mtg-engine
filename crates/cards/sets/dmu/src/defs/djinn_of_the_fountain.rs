use crate::helpers::*;
use crate::ids::DJINN_OF_THE_FOUNTAIN;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Djinn of the Fountain: Flying
// Whenever you cast an instant or sorcery spell, choose one —
// • This creature gets +1/+1 until end of turn.
// • Exile this creature. Return it to the battlefield under its owner's control at the beginning of the next end step.
// • Scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DJINN_OF_THE_FOUNTAIN,
        "Djinn of the Fountain",
        "{4}{U}{U}",
        &["Djinn"],
        4,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered_modal(
            you_cast_instant_or_sorcery(),
            None,
            vec![
                (vec![], Effect::pump_self(1, 1)),
                (
                    vec![],
                    Effect::seq(vec![
                        Effect::exile(Objects::This).named("exiled"),
                        at_next_end_step(Effect::PutOntoBattlefield {
                            what: Objects::named("exiled"),
                            owner_controls: true,
                            tapped: false,
                            counters: vec![],
                            under: None,
                            attached_to: None,
                        }),
                    ]),
                ),
                (vec![], Effect::scry(1)),
            ],
            false,
        )
        .with_text("Whenever you cast an instant or sorcery spell, choose one —\n• This creature gets +1/+1 until end of turn.\n• Exile this creature. Return it to the battlefield under its owner's control at the beginning of the next end step.\n• Scry 1."),
    )
}
