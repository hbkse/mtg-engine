use crate::ids::ANCIENT_AMPHITHEATER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Ancient Amphitheater: As this land enters, you may reveal a Giant card from your hand. If you don't, this land enters tapped.
// {T}: Add {R} or {W}.
pub fn card() -> CardDefinition {
    CardDefinition::land(ANCIENT_AMPHITHEATER, "Ancient Amphitheater")
        .with_ability(Ability::Static(
            StaticAbility::reveal_from_hand_or_enters_tapped(
                ObjectFilter::card_in_hand().subtype("Giant"),
            ),
        ))
        .with_ability(Ability::tap_for_mana_of_choice(&[
            ManaType::Red,
            ManaType::White,
        ]))
}
