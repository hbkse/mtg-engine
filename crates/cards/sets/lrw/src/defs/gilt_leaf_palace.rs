use crate::ids::GILT_LEAF_PALACE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Gilt-Leaf Palace: As this land enters, you may reveal an Elf card from your hand. If you don't, this land enters tapped.
// {T}: Add {B} or {G}.
pub fn card() -> CardDefinition {
    CardDefinition::land(GILT_LEAF_PALACE, "Gilt-Leaf Palace")
        .with_ability(Ability::Static(
            StaticAbility::reveal_from_hand_or_enters_tapped(
                ObjectFilter::card_in_hand().subtype("Elf"),
            ),
        ))
        .with_ability(Ability::tap_for_mana_of_choice(&[
            ManaType::Black,
            ManaType::Green,
        ]))
}
