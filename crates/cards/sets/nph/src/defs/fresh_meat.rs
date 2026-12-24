use crate::helpers::*;
use crate::ids::FRESH_MEAT;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::ObjectFilter;

// Fresh Meat: Create a 3/3 green Beast creature token for each creature put into your graveyard from the battlefield this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FRESH_MEAT, "Fresh Meat", "{3}{G}").spell(
        vec![],
        Effect::create_tokens_for(
            PlayerRef::Controller,
            token("nph", token_ids::BEAST_3_3_GREEN),
            // Rule 608.2h: tokens count too (they reach the graveyard
            // briefly); the creatures judged as they left.
            Amount::CountEvents {
                event: EventFilter::dies(ObjectFilter::creature().you_own()),
                window: Window::ThisTurn,
            },
        ),
    )
}
