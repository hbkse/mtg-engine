use crate::helpers::*;
use crate::ids::XYRIS_THE_WRITHING_STORM;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Xyris, the Writhing Storm: Flying
// Whenever an opponent draws a card except the first one they draw in each of their draw steps, create a 1/1 green Snake creature token.
// Whenever Xyris deals combat damage to a player, you and that player each draw that many cards.
pub fn card() -> CardDefinition {
    // "The first one they draw in each of their draw steps": it's their
    // draw step, and it's their only draw of the step so far.
    let first_in_their_draw_step = Condition::All(vec![
        Condition::Not(Box::new(Condition::YourTurn)),
        Condition::DuringStep(mtg_engine_core::turn::Step::Draw),
        Condition::Not(Box::new(Condition::AmountAtLeast {
            amount: Amount::CountEvents {
                event: EventFilter::drew(Who::Opponent),
                window: Window::ThisStep,
            },
            n: 2,
        })),
    ]);
    CardDefinition::creature(
        XYRIS_THE_WRITHING_STORM,
        "Xyris, the Writhing Storm",
        "{2}{G}{U}{R}",
        &["Snake", "Leviathan"],
        3,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::While {
                trigger: Box::new(Trigger::draws(Who::Opponent, None)),
                condition: Condition::Not(Box::new(first_in_their_draw_step)),
            },
            vec![],
            Effect::create_tokens(token("c20", token_ids::SNAKE_1_1_GREEN), 1),
        )
        .with_text("Whenever an opponent draws a card except the first one they draw in each of their draw steps, create a 1/1 green Snake creature token."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::EventAmount,
                },
                Effect::DrawCards {
                    player: PlayerRef::Triggering,
                    count: Amount::EventAmount,
                },
            ]),
        )
        .with_text("Whenever Xyris deals combat damage to a player, you and that player each draw that many cards."),
    )
}
