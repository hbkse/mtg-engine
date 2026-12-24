use crate::helpers::*;
use crate::ids::BELLIGERENT_GUEST;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Belligerent Guest: Trample
// Whenever this creature deals combat damage to a player, create a Blood token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BELLIGERENT_GUEST,
        "Belligerent Guest",
        "{2}{R}",
        &["Vampire"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::create_tokens(token("vow", token_ids::BLOOD), 1),
        )
        .with_text("Whenever this creature deals combat damage to a player, create a Blood token."),
    )
}
