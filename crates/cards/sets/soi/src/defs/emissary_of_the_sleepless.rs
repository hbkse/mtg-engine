use crate::helpers::*;
use crate::ids::EMISSARY_OF_THE_SLEEPLESS;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Emissary of the Sleepless: Flying
// When this creature enters, if a creature died this turn, create a 1/1 white Spirit creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EMISSARY_OF_THE_SLEEPLESS,
        "Emissary of the Sleepless",
        "{4}{W}",
        &["Spirit"],
        2,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::creature_died_this_turn(),
            vec![],
            Effect::create_tokens(token("soi", token_ids::SPIRIT_1_1_WHITE_FLYING), 1),
        )
        .with_text("When this creature enters, if a creature died this turn, create a 1/1 white Spirit creature token with flying."),
    )
}
