use crate::helpers::*;
use crate::ids::FALCON_ABOMINATION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Falcon Abomination: Flying
// When this creature enters, create a 2/2 black Zombie creature token with decayed. (It can't block. When it attacks, sacrifice it at end of combat.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FALCON_ABOMINATION,
        "Falcon Abomination",
        "{2}{U}",
        &["Zombie", "Bird"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("mid", token_ids::ZOMBIE_2_2_BLACK_DECAYED),
            1,
        ))
        .with_text(
            "When this creature enters, create a 2/2 black Zombie creature token with decayed.",
        ),
    )
}
