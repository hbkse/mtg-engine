use crate::ids::DAKMOR_SALVAGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Dakmor Salvage: This land enters tapped.
// {T}: Add {B}.
// Dredge 2 (If you would draw a card, you may mill two cards instead. If you do, return this card from your graveyard to your hand.)
pub fn card() -> CardDefinition {
    CardDefinition::land(DAKMOR_SALVAGE, "Dakmor Salvage")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(ManaType::Black))
        .with_ability(Ability::dredge(2))
}
