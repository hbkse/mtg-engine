use crate::helpers::*;
use crate::ids::GNAWING_CRESCENDO;
use crate::token_ids;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Gnawing Crescendo: Creatures you control get +2/+0 until end of turn. Whenever a nontoken creature you control dies this turn, create a 1/1 black Rat creature token with "This token can't block."
pub fn card() -> CardDefinition {
    CardDefinition::instant(GNAWING_CRESCENDO, "Gnawing Crescendo", "{2}{R}").spell(
        vec![],
        Effect::seq(vec![
            pump_all(creatures_you_control(), Amount::Fixed(2)),
            Effect::delayed(
                DelayedAt::WheneverThisTurn(Box::new(Trigger::dies(
                    ObjectFilter::creature().you_control().token(false),
                ))),
                Effect::create_tokens(
                    token("woe", token_ids::RAT_1_1_BLACK_THIS_TOKEN_CANT_BLOCK),
                    1,
                ),
            ),
        ]),
    )
}
