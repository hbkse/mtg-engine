use crate::ids::SECLUDED_GLEN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Secluded Glen: As this land enters, you may reveal a Faerie card from your hand. If you don't, this land enters tapped.
// {T}: Add {U} or {B}.
pub fn card() -> CardDefinition {
    CardDefinition::land(SECLUDED_GLEN, "Secluded Glen")
        .with_ability(Ability::Static(
            StaticAbility::reveal_from_hand_or_enters_tapped(
                ObjectFilter::card_in_hand().subtype("Faerie"),
            ),
        ))
        .with_ability(Ability::tap_for_mana_of_choice(&[
            ManaType::Blue,
            ManaType::Black,
        ]))
}
