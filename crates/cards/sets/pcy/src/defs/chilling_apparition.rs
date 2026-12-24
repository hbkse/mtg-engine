use crate::helpers::*;
use crate::ids::CHILLING_APPARITION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// Chilling Apparition: {B}: Regenerate this creature.
// Whenever this creature deals combat damage to a player, that player discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHILLING_APPARITION,
        "Chilling Apparition",
        "{2}{B}",
        &["Spirit"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(vec![mana("{B}")], vec![], Effect::regenerate(Objects::This))
            .with_text("{B}: Regenerate this creature."),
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
}
