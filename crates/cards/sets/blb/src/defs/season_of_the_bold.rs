use crate::helpers::*;
use crate::ids::SEASON_OF_THE_BOLD;
use crate::token_ids;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayUntil, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Season of the Bold: Choose up to five {P} worth of modes. You may choose the same mode more than once.
// {P} — Create a tapped Treasure token.
// {P}{P} — Exile the top two cards of your library. Until the end of your next turn, you may play them.
// {P}{P}{P} — Until the end of your next turn, whenever you cast a spell, Season of the Bold deals 2 damage to up to one target creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SEASON_OF_THE_BOLD, "Season of the Bold", "{3}{R}{R}").pawprint_modes(
        5,
        vec![
            (
                1,
                vec![],
                Effect::CreateTokens {
                    player: PlayerRef::Controller,
                    token: Box::new(token("blb", token_ids::TREASURE)),
                    count: Amount::Fixed(1),
                    tapped: true,
                    counters: vec![],
                    attached_to: None,
                },
            ),
            (
                2,
                vec![],
                may_play_top(2, None, PlayUntil::EndOfYourNextTurn),
            ),
            (
                3,
                vec![],
                // Rule 603.7b: a delayed triggered ability with a stated
                // duration, choosing its target as it triggers (603.3d).
                Effect::delayed_targeting(
                    DelayedAt::WheneverUntilEndOfYourNextTurn(Box::new(Trigger::you_cast(
                        ObjectFilter::spell(),
                    ))),
                    vec![TargetSpec::creature().optional()],
                    Effect::damage(2, 0),
                ),
            ),
        ],
    )
}
