use crate::helpers::*;
use crate::ids::THE_CAVE_OF_TWO_LOVERS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// The Cave of Two Lovers: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Create two 1/1 white Ally creature tokens.
// II — Search your library for a Mountain or Cave card, reveal it, put it into your hand, then shuffle.
// III — Earthbend 3. (Target land you control becomes a 0/0 creature with haste that's still a land. Put three +1/+1 counters on it. When it dies or is exiled, return it to the battlefield tapped.)
pub fn card() -> CardDefinition {
    CardDefinition::saga(THE_CAVE_OF_TWO_LOVERS, "The Cave of Two Lovers", "{3}{R}")
        .with_ability(
            Ability::chapter(&[1], vec![], create_ally(2))
                .with_text("I — Create two 1/1 white Ally creature tokens."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                Effect::search_library(ObjectFilter::card_in_library() .subtype("Mountain") .subtype("Cave"), 1, CardDestination::Hand),
            )
            .with_text("II — Search your library for a Mountain or Cave card, reveal it, put it into your hand, then shuffle."),
        )
        .with_ability(
            Ability::chapter(&[3], vec![land_you_control()], Effect::earthbend(0, 3))
                .with_text("III — Earthbend 3. (Target land you control becomes a 0/0 creature with haste that's still a land. Put three +1/+1 counters on it. When it dies or is exiled, return it to the battlefield tapped.)"),
        )
}
