use crate::ids::EMPERORS_VANGUARD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Emperor's Vanguard: Whenever this creature deals combat damage to a player, it explores. (Reveal the top card of your library. Put that card into your hand if it's a land. Otherwise, put a +1/+1 counter on this creature, then put the card back or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EMPERORS_VANGUARD,
        "Emperor's Vanguard",
        "{3}{G}",
        &["Human", "Scout"],
        4,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::explore(),
        )
        .with_text("Whenever this creature deals combat damage to a player, it explores."),
    )
}
