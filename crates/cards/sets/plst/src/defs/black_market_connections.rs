use crate::helpers::*;
use crate::ids::BLACK_MARKET_CONNECTIONS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::turn::Step;

// Black Market Connections: At the beginning of your first main phase, choose one or more —
// • Sell Contraband — Create a Treasure token. You lose 1 life.
// • Buy Information — Draw a card. You lose 2 life.
// • Hire a Mercenary — Create a 3/2 colorless Shapeshifter creature token with changeling. You lose 3 life. (It is every creature type.)
pub fn card() -> CardDefinition {
    let mode = |effect: Effect, life: i32| {
        (
            vec![],
            Effect::seq(vec![effect, lose(life, PlayerRef::Controller)]),
        )
    };
    CardDefinition::enchantment(BLACK_MARKET_CONNECTIONS, "Black Market Connections", "{2}{B}").with_ability(
    Ability::triggered_modal_choose(
        // Rule 505.1a: the first main phase is the precombat one.
        Trigger::step_begins(Step::PrecombatMain, Who::You),
        None,
        3,
        vec![
            mode(
                Effect::create_tokens(token("clb", token_ids::TREASURE), 1),
                1,
            ),
            mode(Effect::draw(1), 2),
            mode(
                Effect::create_tokens(token("clb", token_ids::SHAPESHIFTER_3_2_COLORLESS), 1),
                3,
            ),
        ],
    )
    .choosing_at_least(1)
    .with_text("At the beginning of your first main phase, choose one or more —\n• Sell Contraband — Create a Treasure token. You lose 1 life.\n• Buy Information — Draw a card. You lose 2 life.\n• Hire a Mercenary — Create a 3/2 colorless Shapeshifter creature token with changeling. You lose 3 life."),
)
}
