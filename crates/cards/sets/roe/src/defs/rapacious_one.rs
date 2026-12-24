use crate::helpers::*;
use crate::ids::RAPACIOUS_ONE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Rapacious One: Trample
// Whenever this creature deals combat damage to a player, create that many 0/1 colorless Eldrazi Spawn creature tokens. They have "Sacrifice this token: Add {C}."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAPACIOUS_ONE,
        "Rapacious One",
        "{5}{R}",
        &["Eldrazi", "Drone"],
        5,
        4,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::create_tokens_for(PlayerRef::Controller, token("roe", crate::token_ids::ELDRAZI_SPAWN), Amount::EventAmount),
        )
        .with_text("Whenever this creature deals combat damage to a player, create that many 0/1 colorless Eldrazi Spawn creature tokens. They have \"Sacrifice this token: Add {C}.\""),
    )
}
