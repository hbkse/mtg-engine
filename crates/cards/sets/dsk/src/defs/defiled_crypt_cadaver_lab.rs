use crate::helpers::*;
use crate::ids::DEFILED_CRYPT_CADAVER_LAB;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Defiled Crypt // Cadaver Lab
// Defiled Crypt: Whenever one or more cards leave your graveyard, create a 2/2 black Horror enchantment creature token. This ability triggers only once each turn.
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
// Cadaver Lab: When you unlock this door, return target creature card from your graveyard to your hand.
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
pub fn card() -> CardDefinition {
    let id = DEFILED_CRYPT_CADAVER_LAB;
    CardDefinition::room(
        id.clone(),
        CardDefinition::enchantment(id.clone(), "Defiled Crypt", "{3}{B}")
            .with_subtypes(&["Room"])
            .with_ability(
                Ability::triggered_once_per_turn(
                    cards_leave_your_graveyard(),
                    vec![],
                    Effect::create_tokens(token("dsk", token_ids::HORROR_2_2_BLACK_ENCHANTMENT), 1),
                )
                .with_text("Whenever one or more cards leave your graveyard, create a 2/2 black Horror enchantment creature token. This ability triggers only once each turn."),
            ),
        CardDefinition::enchantment(id, "Cadaver Lab", "{B}")
            .with_subtypes(&["Room"])
            .with_ability(
                Ability::triggered(
                    Trigger::unlocks_this_door(),
                    vec![TargetSpec::object(creature_card_in_your_graveyard())],
                    Effect::ReturnToHand(Objects::Target(0)),
                )
                .with_text("When you unlock this door, return target creature card from your graveyard to your hand."),
            ),
    )
}
