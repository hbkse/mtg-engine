use crate::helpers::*;
use crate::ids::NOTORIOUS_THRONG;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, Window};

// Notorious Throng: Prowl {5}{U} (You may cast this for its prowl cost if you dealt combat damage to a player this turn with a Rogue.)
// Create X 1/1 black Faerie Rogue creature tokens with flying, where X is the damage dealt to your opponents this turn. If this spell's prowl cost was paid, take an extra turn after this one.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(NOTORIOUS_THRONG, "Notorious Throng", "{3}{U}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Rogue"])
        .with_ability(Ability::prowl("{5}{U}"))
        .spell(
            vec![],
            Effect::seq(vec![
                // All damage dealt to opponents this turn, by any source.
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("mor", token_ids::FAERIE_ROGUE_1_1_BLACK),
                    Amount::SumEvents {
                        event: EventFilter::player_dealt_damage(Who::Opponent, None),
                        window: Window::ThisTurn,
                    },
                ),
                // Rule 702.76a.
                Effect::when(
                    Condition::prowl_cost_paid(),
                    Effect::ExtraTurn {
                        player: PlayerRef::Controller,
                        rules: vec![],
                    },
                ),
            ]),
        )
}
