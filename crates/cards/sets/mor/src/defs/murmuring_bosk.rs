use crate::helpers::*;
use crate::ids::MURMURING_BOSK;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Murmuring Bosk: ({T}: Add {G}.)
// As this land enters, you may reveal a Treefolk card from your hand. If you don't, this land enters tapped.
// {T}: Add {W} or {B}. This land deals 1 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::land(MURMURING_BOSK, "Murmuring Bosk")
        .with_subtypes(&["Forest"])
        .with_ability(Ability::tap_for_mana(ManaType::Green))
        .with_ability(Ability::Static(
            StaticAbility::reveal_from_hand_or_enters_tapped(
                ObjectFilter::card_in_hand().subtype("Treefolk"),
            ),
        ))
        .with_ability(pain_land_mana([ManaType::White, ManaType::Black]))
}
