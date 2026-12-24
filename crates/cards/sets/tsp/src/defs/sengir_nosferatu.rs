use crate::helpers::*;
use crate::ids::SENGIR_NOSFERATU;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Sengir Nosferatu: Flying
// {1}{B}, Exile this creature: Create a 1/2 black Bat creature token with flying. It has "{1}{B}, Sacrifice this token: Return an exiled card named Sengir Nosferatu to the battlefield under its owner's control."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SENGIR_NOSFERATU,
        "Sengir Nosferatu",
        "{3}{B}{B}",
        &["Vampire"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(cost("{1}{B}")), Cost::ExileThis],
            vec![],
            Effect::create_tokens(token("tsp", token_ids::BAT_1_2_BLACK), 1),
        )
        .with_text("{1}{B}, Exile this creature: Create a 1/2 black Bat creature token with flying. It has \"{1}{B}, Sacrifice this token: Return an exiled card named Sengir Nosferatu to the battlefield under its owner's control.\""),
    )
}
