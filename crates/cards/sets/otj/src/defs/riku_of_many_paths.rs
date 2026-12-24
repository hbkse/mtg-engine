use crate::helpers::*;
use crate::ids::RIKU_OF_MANY_PATHS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayUntil, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Riku of Many Paths: Whenever you cast a modal spell, choose up to X, where X is the number of times you chose a mode for that spell —
// • Exile the top card of your library. Until the end of your next turn, you may play it.
// • Put a +1/+1 counter on Riku. It gains trample until end of turn.
// • Create a 1/1 blue Bird creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIKU_OF_MANY_PATHS,
        "Riku of Many Paths",
        "{G}{U}{R}",
        &["Human", "Wizard"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        // Rules 700.2 / 700.2d: X is counted as the ability is put on the
        // stack (603.3c).
        Ability::triggered_modal(
            Trigger::you_cast(ObjectFilter::spell().modal()),
            None,
            vec![
                (vec![], may_play_top(1, None, PlayUntil::EndOfYourNextTurn)),
                (
                    vec![],
                    Effect::seq(vec![
                        plus_one_counter(Objects::This),
                        Effect::gain_keyword(Objects::This, Keyword::Trample),
                    ]),
                ),
                (
                    vec![],
                    Effect::create_tokens(token("otj", token_ids::BIRD_1_1_BLUE_FLYING), 1),
                ),
            ],
            false,
        )
        .choosing_amount(Amount::Quantity {
            of: Objects::Triggering,
            what: Quantity::ModesChosen,
        })
        .choosing_up_to()
        .with_text("Whenever you cast a modal spell, choose up to X, where X is the number of times you chose a mode for that spell —\n• Exile the top card of your library. Until the end of your next turn, you may play it.\n• Put a +1/+1 counter on Riku. It gains trample until end of turn.\n• Create a 1/1 blue Bird creature token with flying."),
    )
}
