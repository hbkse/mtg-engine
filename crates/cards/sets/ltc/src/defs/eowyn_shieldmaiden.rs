use crate::helpers::*;
use crate::ids::EOWYN_SHIELDMAIDEN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Éowyn, Shieldmaiden: First strike
// At the beginning of combat on your turn, if another Human entered the battlefield under your control this turn, create two 2/2 red Human Knight creature tokens with trample and haste. Then if you control six or more Humans, draw a card.
pub fn card() -> CardDefinition {
    let human = || ObjectFilter::permanent().subtype("Human");
    CardDefinition::creature(EOWYN_SHIELDMAIDEN, "Éowyn, Shieldmaiden", "{2}{U}{R}{W}", &["Human", "Knight"], 5, 4)
        .legendary()
        .with_keywords(&[Keyword::FirstStrike])
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                Condition::happened_this_turn(
                    EventFilter::enters(human().other()).by(Who::You),
                ),
                vec![],
                Effect::seq(vec![
                    Effect::create_tokens(token("ltc", token_ids::HUMAN_KNIGHT_2_2_RED), 2),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: count(human().you_control()),
                            n: 6,
                        },
                        Effect::draw(1),
                    ),
                ]),
            )
            .with_text("At the beginning of combat on your turn, if another Human entered the battlefield under your control this turn, create two 2/2 red Human Knight creature tokens with trample and haste. Then if you control six or more Humans, draw a card."),
        )
}
