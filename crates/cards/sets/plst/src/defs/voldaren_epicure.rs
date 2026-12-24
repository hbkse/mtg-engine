use crate::helpers::*;
use crate::ids::VOLDAREN_EPICURE;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Voldaren Epicure: When this creature enters, it deals 1 damage to each opponent. Create a Blood token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VOLDAREN_EPICURE,
        "Voldaren Epicure",
        "{R}",
        &["Vampire"],
        1,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            damage_each_opponent(1),
            Effect::create_tokens(token("vow", token_ids::BLOOD), 1),
        ]))
        .with_text(
            "When this creature enters, it deals 1 damage to each opponent. Create a Blood token.",
        ),
    )
}
