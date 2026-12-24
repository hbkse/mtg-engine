use crate::helpers::*;
use crate::ids::CRUSTACEAN_COMMANDO;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Crustacean Commando: When this creature enters, create a Mutagen token. (It's an artifact with "{1}, {T}, Sacrifice this token: Put a +1/+1 counter on target creature. Activate only as a sorcery.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRUSTACEAN_COMMANDO,
        "Crustacean Commando",
        "{1}{U}",
        &["Crab", "Mutant", "Soldier"],
        0,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::create_tokens(token("tmt", token_ids::MUTAGEN), 1),
        )
        .with_text("When this creature enters, create a Mutagen token."),
    )
}
