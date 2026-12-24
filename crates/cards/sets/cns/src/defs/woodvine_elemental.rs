use crate::helpers::*;
use crate::ids::WOODVINE_ELEMENTAL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Woodvine Elemental: Trample
// Parley — Whenever this creature attacks, each player reveals the top card of their library. For each nonland card revealed this way, attacking creatures you control get +1/+1 until end of turn. Then each player draws a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WOODVINE_ELEMENTAL,
        "Woodvine Elemental",
        "{4}{G}{W}",
        &["Elemental"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            parley(|nonland| {
                pump_by(
                    Objects::Matching(creatures_you_control().attacking()),
                    nonland.clone(),
                    nonland,
                )
            }),
        )
        .with_text("Parley — Whenever this creature attacks, each player reveals the top card of their library. For each nonland card revealed this way, attacking creatures you control get +1/+1 until end of turn. Then each player draws a card."),
    )
}
