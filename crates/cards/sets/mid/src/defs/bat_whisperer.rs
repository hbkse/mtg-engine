use crate::helpers::*;
use crate::ids::BAT_WHISPERER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Bat Whisperer: When this creature enters, if an opponent lost life this turn, create a 1/1 black Bat creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BAT_WHISPERER, "Bat Whisperer", "{3}{B}", &["Vampire"], 4, 2)
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::opponent_lost_life_this_turn(),
                vec![],
                Effect::create_tokens(token("mid", token_ids::BAT_1_1_BLACK), 1),
            )
            .with_text("When this creature enters, if an opponent lost life this turn, create a 1/1 black Bat creature token with flying."),
        )
}
