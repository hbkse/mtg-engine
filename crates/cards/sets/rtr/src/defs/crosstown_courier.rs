use crate::ids::CROSSTOWN_COURIER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Crosstown Courier: Whenever this creature deals combat damage to a player, that player mills that many cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CROSSTOWN_COURIER, "Crosstown Courier", "{1}{U}", &["Vedalken"], 2, 1).with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::Mill {
                player: PlayerRef::Triggering,
                count: Amount::EventAmount,
            },
        )
        .with_text("Whenever this creature deals combat damage to a player, that player mills that many cards."),
    )
}
