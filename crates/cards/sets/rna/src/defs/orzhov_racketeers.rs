use crate::helpers::*;
use crate::ids::ORZHOV_RACKETEERS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;

// Orzhov Racketeers: Whenever this creature deals combat damage to a player, that player discards a card.
// Afterlife 2 (When this creature dies, create two 1/1 white and black Spirit creature tokens with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORZHOV_RACKETEERS,
        "Orzhov Racketeers",
        "{4}{B}",
        &["Human", "Rogue"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            discard_for(1, PlayerRef::Triggering),
        )
        .with_text(
            "Whenever this creature deals combat damage to a player, that player discards a card.",
        ),
    )
    .with_ability(Ability::afterlife(2))
}
