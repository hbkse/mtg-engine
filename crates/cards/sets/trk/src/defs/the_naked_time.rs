use crate::helpers::*;
use crate::ids::THE_NAKED_TIME;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Land, Supertype::Basic};
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// The Naked Time: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Search your library for a basic Mountain card, put it onto the battlefield tapped, then shuffle.
// II — Whenever a creature you control enters this turn, put a +1/+1 counter on it and it gains haste until end of turn.
// III — Sacrifice a land.
pub fn card() -> CardDefinition {
    CardDefinition::saga(THE_NAKED_TIME, "The Naked Time", "{1}{R}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::search_library(
                    ObjectFilter::card_in_library()
                        .with_type(Land)
                        .supertype(Basic)
                        .subtype("Mountain"),
                    1,
                    CardDestination::BattlefieldTapped,
                ),
            )
            .with_text("I — Search your library for a basic Mountain card, put it onto the battlefield tapped, then shuffle."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                // Rule 603.7b: a delayed trigger lasting this turn.
                Effect::delayed(
                    DelayedAt::WheneverThisTurn(Box::new(Trigger::enters(
                        creatures_you_control(),
                    ))),
                    Effect::seq(vec![
                        plus_counter(Objects::Triggering),
                        Effect::gain_keyword(
                            mtg_engine_core::effect::Objects::Triggering,
                            mtg_engine_core::ability::Keyword::Haste,
                        ),
                    ]),
                ),
            )
            .with_text("II — Whenever a creature you control enters this turn, put a +1/+1 counter on it and it gains haste until end of turn."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::PlayerSacrifices {
                    player: PlayerRef::Controller,
                    filter: ObjectFilter::permanent().with_type(Land),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("III — Sacrifice a land."),
        )
}
