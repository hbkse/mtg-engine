use crate::ids::FARIDEH_DEVILS_CHOSEN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};

// Farideh, Devil's Chosen: Dark One's Own Luck — Whenever you roll one or more dice, Farideh gains flying and menace until end of turn. If any of those results was 10 or higher, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FARIDEH_DEVILS_CHOSEN,
        "Farideh, Devil's Chosen",
        "{2}{U}{R}",
        &["Tiefling", "Warlock"],
        3,
        3,
    )
    .legendary()
    // Rule 706.2: the results, modifiers applied; the trigger's amount is
    // the highest of the dice rolled.
    .with_ability(
        Ability::triggered(
            Trigger::rolls_dice(Who::You),
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::This, Keyword::Flying),
                Effect::gain_keyword(Objects::This, Keyword::Menace),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::EventAmount,
                        n: 10,
                    },
                    Effect::draw(1),
                ),
            ]),
        )
        .with_text("Dark One's Own Luck — Whenever you roll one or more dice, Farideh gains flying and menace until end of turn. If any of those results was 10 or higher, draw a card."),
    )
}
