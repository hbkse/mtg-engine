use crate::ids::AUNTIES_HOVEL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Auntie's Hovel: As this land enters, you may reveal a Goblin card from your hand. If you don't, this land enters tapped.
// {T}: Add {B} or {R}.
pub fn card() -> CardDefinition {
    CardDefinition::land(AUNTIES_HOVEL, "Auntie's Hovel")
        .with_ability(Ability::Static(
            StaticAbility::reveal_from_hand_or_enters_tapped(
                ObjectFilter::card_in_hand().subtype("Goblin"),
            ),
        ))
        .with_ability(Ability::tap_for_mana_of_choice(&[
            ManaType::Black,
            ManaType::Red,
        ]))
}
