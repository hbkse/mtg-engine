use crate::helpers::*;
use crate::ids::FUNERAL_ROOM_AWAKENING_HALL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Funeral Room // Awakening Hall
// Funeral Room: Whenever a creature you control dies, each opponent loses 1 life and you gain 1 life.
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
// Awakening Hall: When you unlock this door, return all creature cards from your graveyard to the battlefield.
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
pub fn card() -> CardDefinition {
    let id = FUNERAL_ROOM_AWAKENING_HALL;
    CardDefinition::room(
        id.clone(),
        CardDefinition::enchantment(id.clone(), "Funeral Room", "{2}{B}")
            .with_subtypes(&["Room"])
            .with_ability(
                Ability::triggered(
                    Trigger::dies(creatures_you_control()),
                    vec![],
                    drain(1),
                )
                .with_text("Whenever a creature you control dies, each opponent loses 1 life and you gain 1 life."),
            ),
        CardDefinition::enchantment(id, "Awakening Hall", "{6}{B}{B}")
            .with_subtypes(&["Room"])
            .with_ability(
                Ability::triggered(
                    Trigger::unlocks_this_door(),
                    vec![],
                    Effect::PutOntoBattlefield {
                        what: Objects::Matching(creature_card_in_your_graveyard()),
                        owner_controls: false,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    },
                )
                .with_text("When you unlock this door, return all creature cards from your graveyard to the battlefield."),
            ),
    )
}
