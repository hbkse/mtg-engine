use crate::ids::GENESTEALER_LOCUS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Genestealer Locus: Neurotraumal Rod — Whenever a creature attacks you, it gets -1/-0 until end of turn.
// Whenever a creature attacks one of your opponents, it gets +0/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GENESTEALER_LOCUS,
        "Genestealer Locus",
        "{3}{U}",
        &["Tyranid", "Human"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            // You, not a planeswalker you control.
            Trigger::attacks(ObjectFilter::creature().attacking_player(ControllerFilter::You)),
            vec![],
            Effect::pump(Objects::Triggering, -1, 0),
        )
        .with_text(
            "Neurotraumal Rod — Whenever a creature attacks you, it gets -1/-0 until end of turn.",
        ),
    )
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::creature().attacking_player(ControllerFilter::Opponent)),
            vec![],
            Effect::pump(Objects::Triggering, 0, 1),
        )
        .with_text(
            "Whenever a creature attacks one of your opponents, it gets +0/+1 until end of turn.",
        ),
    )
}
