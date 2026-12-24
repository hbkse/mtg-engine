use crate::helpers::*;
use crate::ids::THE_RAVENS_WARNING;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// The Raven's Warning: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Create a 1/1 blue Bird creature token with flying. You gain 2 life.
// II — Whenever one or more creatures you control with flying deal combat damage to a player this turn, look at that player's hand and draw a card.
// III — You may put a card you own from outside the game on top of your library.
pub fn card() -> CardDefinition {
    CardDefinition::saga(THE_RAVENS_WARNING, "The Raven's Warning", "{1}{W}{U}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::seq(vec![
                    Effect::create_tokens(token("khm", token_ids::BIRD_1_1_BLUE_FLYING), 1),
                    Effect::gain_life(2),
                ]),
            )
            .with_text("I — Create a 1/1 blue Bird creature token with flying. You gain 2 life."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                // Once per combat damage step for each player dealt damage
                // (rule 603.2c, "one or more").
                Effect::delayed(
                    DelayedAt::WheneverThisTurn(Box::new(Trigger::OneOrMore(
                        EventFilter::new(EventKind::DamageDealt)
                            .source(
                                ObjectFilter::creature()
                                    .with_keyword(Keyword::Flying)
                                    .you_control(),
                            )
                            .with(EventPredicate::Combat(true))
                            .by(Who::Any),
                    ))),
                    Effect::seq(vec![
                        Effect::look_at_hand(ControllerFilter::TriggeringPlayer),
                        Effect::draw(1),
                    ]),
                ),
            )
            .with_text("II — Whenever one or more creatures you control with flying deal combat damage to a player this turn, look at that player's hand and draw a card."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::from_outside_game_to_library_top(ObjectFilter::in_zone(FilterZone::Any)),
            )
            .with_text(
                "III — You may put a card you own from outside the game on top of your library.",
            ),
        )
}
