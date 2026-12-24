use crate::ids::HEARTLESS_CONSCRIPTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayTerms, PlayUntil};
use mtg_engine_core::target::ObjectFilter;

// Heartless Conscription: Exile all creatures. For each card exiled this way, you may play that card for as long as it remains exiled, and mana of any type can be spent to cast that spell. Exile Heartless Conscription.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        HEARTLESS_CONSCRIPTION,
        "Heartless Conscription",
        "{6}{B}{B}",
    )
    .spell(
        vec![],
        Effect::seq(vec![
            Effect::exile(Objects::Matching(ObjectFilter::creature())).named("exiled"),
            // Each of them, a land card too (rule 601.1a: "play").
            Effect::MayPlay {
                what: Objects::named("exiled"),
                choose: None,
                until: PlayUntil::WhileExiled,
                free: false,
                cast_only: false,
                terms: PlayTerms {
                    any_mana: true,
                    ..Default::default()
                },
            },
            Effect::exile(Objects::This),
        ]),
    )
}
