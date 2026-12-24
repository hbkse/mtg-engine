use crate::helpers::*;
use crate::ids::JOIN_THE_DEAD;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Join the Dead: Target creature gets -5/-5 until end of turn.
// Descend 4 — That creature gets -10/-10 until end of turn instead if there are four or more permanent cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::instant(JOIN_THE_DEAD, "Join the Dead", "{1}{B}{B}").spell(
        vec![TargetSpec::creature()],
        // Rule 700.11: permanent cards in your graveyard as it resolves.
        Effect::if_else(
            Condition::AmountAtLeast {
                amount: count(permanent_card(FilterZone::Graveyard).you_control()),
                n: 4,
            },
            Effect::pump(0, -10, -10),
            Effect::pump(0, -5, -5),
        ),
    )
}
