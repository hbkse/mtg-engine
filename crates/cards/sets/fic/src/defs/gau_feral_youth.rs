use crate::helpers::*;
use crate::ids::GAU_FERAL_YOUTH;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::turn::Step;

// Gau, Feral Youth: Rage — Whenever Gau attacks, put a +1/+1 counter on it.
// At the beginning of each end step, if a card left your graveyard this turn, Gau deals damage equal to its power to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GAU_FERAL_YOUTH,
        "Gau, Feral Youth",
        "{1}{R}",
        &["Human", "Berserker"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::when_attacks(Effect::plus_one_counters_on_self(1))
            .with_text("Rage — Whenever Gau attacks, put a +1/+1 counter on it."),
    )
    .with_ability(
        // Rule 603.4: an intervening "if". 608.2h: its power as it last
        // existed if it has left the battlefield.
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::Any),
            card_left_your_graveyard_this_turn(),
            vec![],
            deals_its(
                Objects::This,
                DamageTo::Players(PlayerRef::EachOpponent),
                Quantity::Power,
            ),
        )
        .with_text("At the beginning of each end step, if a card left your graveyard this turn, Gau deals damage equal to its power to each opponent."),
    )
}
