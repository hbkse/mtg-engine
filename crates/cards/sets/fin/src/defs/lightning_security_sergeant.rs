use crate::helpers::*;
use crate::ids::LIGHTNING_SECURITY_SERGEANT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayUntil;

// Lightning, Security Sergeant: Menace (This creature can't be blocked except by two or more creatures.)
// Whenever Lightning deals combat damage to a player, exile the top card of your library. You may play that card for as long as you control Lightning.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIGHTNING_SECURITY_SERGEANT,
        "Lightning, Security Sergeant",
        "{2}{R}",
        &["Human", "Soldier"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            may_play_top(1, None, PlayUntil::WhileYouControlSource),
        )
        .with_text("Whenever Lightning deals combat damage to a player, exile the top card of your library. You may play that card for as long as you control Lightning."),
    )
}
