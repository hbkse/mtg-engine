use crate::helpers::*;
use crate::ids::DRAGON_BROODMOTHER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::turn::Step;

// Dragon Broodmother: Flying
// At the beginning of each upkeep, create a 1/1 red and green Dragon creature token with flying and devour 2. (As the token enters, you may sacrifice any number of creatures. It enters with twice that many +1/+1 counters on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(DRAGON_BROODMOTHER, "Dragon Broodmother", "{2}{R}{R}{R}{G}", &["Dragon"], 4, 4)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::Any),
                vec![],
                Effect::create_tokens(token("arb", token_ids::DRAGON_1_1_RED_GREEN), 1),
            )
            .with_text("At the beginning of each upkeep, create a 1/1 red and green Dragon creature token with flying and devour 2. (As the token enters, you may sacrifice any number of creatures. It enters with twice that many +1/+1 counters on it.)"),
        )
}
