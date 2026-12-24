use crate::helpers::*;
use crate::ids::HOBBLING_ZOMBIE;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Hobbling Zombie: Deathtouch
// When this creature dies, create a 2/2 black Zombie creature token with decayed.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOBBLING_ZOMBIE,
        "Hobbling Zombie",
        "{2}{B}",
        &["Zombie"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::when_dies(Effect::create_tokens(
            token("mid", token_ids::ZOMBIE_2_2_BLACK_DECAYED),
            1,
        ))
        .with_text(
            "When this creature dies, create a 2/2 black Zombie creature token with decayed.",
        ),
    )
}
