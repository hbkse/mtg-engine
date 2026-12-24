use crate::helpers::*;
use crate::ids::ECCENTRIC_PESTFINDER_TURN_STONES;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::turn::Step;

// Eccentric Pestfinder: Trample
// At the beginning of each end step, if you gained life this turn, this creature becomes prepared. (While it's prepared, you may cast a copy of its spell. Doing so unprepares it.)
// // Turn Stones: For each opponent, you create a 1/1 black and green Pest creature token with "When this token dies, you gain 1 life."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ECCENTRIC_PESTFINDER_TURN_STONES,
        "Eccentric Pestfinder",
        "{2}{B}{G}",
        &["Troll", "Druid"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::Any),
            gained_life_this_turn(),
            vec![],
            Effect::BecomePrepared(Objects::This),
        )
        .with_text("At the beginning of each end step, if you gained life this turn, this creature becomes prepared."),
    )
    .with_prepare_spell(
        // "For each opponent": one, with two players.
        CardDefinition::sorcery(ECCENTRIC_PESTFINDER_TURN_STONES, "Turn Stones", "{B}{G}").spell(
            vec![],
            Effect::create_tokens(
                token(
                    "soc",
                    token_ids::PEST_1_1_BLACK_GREEN_WHEN_THIS_CREATURE_DIES,
                ),
                1,
            ),
        ),
    )
}
