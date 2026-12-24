use crate::helpers::*;
use crate::ids::ORNITHARCH;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Ornitharch: Flying
// Tribute 2 (As this creature enters, an opponent of your choice may put two +1/+1 counters on it.)
// When this creature enters, if tribute wasn't paid, create two 1/1 white Bird creature tokens with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ORNITHARCH, "Ornitharch", "{3}{W}{W}", &["Archon"], 3, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::tribute(2))
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::tribute_not_paid(),
                vec![],
                Effect::create_tokens(token("bng", token_ids::BIRD_1_1_WHITE), 2),
            )
            .with_text("When this creature enters, if tribute wasn't paid, create two 1/1 white Bird creature tokens with flying."),
        )
}
