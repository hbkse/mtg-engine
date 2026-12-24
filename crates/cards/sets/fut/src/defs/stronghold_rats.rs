use crate::helpers::*;
use crate::ids::STRONGHOLD_RATS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;

// Stronghold Rats: Shadow (This creature can block or be blocked by only creatures with shadow.)
// Whenever this creature deals combat damage to a player, each player discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STRONGHOLD_RATS,
        "Stronghold Rats",
        "{2}{B}",
        &["Rat"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Shadow])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            discard_for(1, PlayerRef::EachPlayer),
        )
        .with_text("Whenever this creature deals combat damage to a player, each player discards a card."),
    )
}
