use crate::helpers::*;
use crate::ids::DEATHKNELL_BERSERKER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Deathknell Berserker: When this creature dies, if its power was 3 or greater, create a 2/2 black Zombie Berserker creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEATHKNELL_BERSERKER,
        "Deathknell Berserker",
        "{1}{B}",
        &["Elf", "Berserker"],
        2,
        2,
    )
    .with_ability(
        // Rule 603.4: an intervening "if"; its power as it last existed.
        Ability::triggered_if(
            Trigger::this_dies(),
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::creature().min_power(3),
            },
            vec![],
            Effect::create_tokens(token("khm", token_ids::ZOMBIE_BERSERKER), 1),
        )
        .with_text("When this creature dies, if its power was 3 or greater, create a 2/2 black Zombie Berserker creature token."),
    )
}
