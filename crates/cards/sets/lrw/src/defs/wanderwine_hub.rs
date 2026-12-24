use crate::ids::WANDERWINE_HUB;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Wanderwine Hub: As this land enters, you may reveal a Merfolk card from your hand. If you don't, this land enters tapped.
// {T}: Add {W} or {U}.
pub fn card() -> CardDefinition {
    CardDefinition::land(WANDERWINE_HUB, "Wanderwine Hub")
        .with_ability(Ability::Static(
            StaticAbility::reveal_from_hand_or_enters_tapped(
                ObjectFilter::card_in_hand().subtype("Merfolk"),
            ),
        ))
        .with_ability(Ability::tap_for_mana_of_choice(&[
            ManaType::White,
            ManaType::Blue,
        ]))
}
