use crate::helpers::*;
use crate::ids::FEYWILD_CARETAKER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Feywild Caretaker: When this creature enters, you take the initiative.
// At the beginning of your end step, if you have the initiative, create a 1/1 blue Faerie Dragon creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FEYWILD_CARETAKER, "Feywild Caretaker", "{4}{U}", &["Orc", "Wizard"], 3, 4)
        .with_ability(Ability::when_enters(Effect::take_the_initiative()).with_text("When this creature enters, you take the initiative."))
        .with_ability(
            Ability::triggered_if(
                Trigger::your_end_step(),
                Condition::you_have_the_initiative(),
                vec![],
                Effect::create_tokens(token("clb", token_ids::FAERIE_DRAGON), 1),
            )
            .with_text("At the beginning of your end step, if you have the initiative, create a 1/1 blue Faerie Dragon creature token with flying."),
        )
}
