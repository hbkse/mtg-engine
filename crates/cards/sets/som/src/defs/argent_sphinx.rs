use crate::helpers::*;
use crate::ids::ARGENT_SPHINX;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Argent Sphinx: Flying
// Metalcraft — {U}: Exile this creature. Return it to the battlefield under your control at the beginning of the next end step. Activate only if you control three or more artifacts.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ARGENT_SPHINX, "Argent Sphinx", "{2}{U}{U}", &["Sphinx"], 4, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            activated(
                vec![mana("{U}")],
                vec![],
                Effect::seq(vec![
                    Effect::exile(Objects::This).named("exiled"),
                    // Rule 603.7c: the exiled card, fixed now.
                    at_next_end_step(Effect::PutOntoBattlefield {
                        what: Objects::named("exiled"),
                        owner_controls: false,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    }),
                ]),
                false,
                false,
                Some(metalcraft()),
            )
            .with_text("{U}: Exile this creature. Return it to the battlefield under your control at the beginning of the next end step. Activate only if you control three or more artifacts."),
        )
}
