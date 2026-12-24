use crate::helpers::*;
use crate::ids::ELDRAZI_CONFLUENCE;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Eldrazi Confluence: Choose three. You may choose the same mode more than once.
// • Target creature gets +3/-3 until end of turn.
// • Exile target nonland permanent, then return it to the battlefield tapped under its owner's control.
// • Create a 1/1 colorless Eldrazi Scion creature token with "Sacrifice this token: Add {C}."
pub fn card() -> CardDefinition {
    CardDefinition::instant(ELDRAZI_CONFLUENCE, "Eldrazi Confluence", "{2}{C}{C}").modal_choose(
        3,
        true,
        vec![
            (vec![TargetSpec::creature()], Effect::pump(0, 3, -3)),
            (
                vec![TargetSpec::object(nonland_permanent())],
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)).named("exiled"),
                    // Rule 400.7: it returns as a new object.
                    Effect::PutOntoBattlefield {
                        what: Objects::named("exiled"),
                        owner_controls: true,
                        under: None,
                        attached_to: None,
                        tapped: true,
                        counters: vec![],
                    },
                ]),
            ),
            (
                vec![],
                Effect::create_tokens(token("m3c", token_ids::ELDRAZI_SCION), 1),
            ),
        ],
    )
}
