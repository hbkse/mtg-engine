use crate::ids::GREAT_FURNACE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::mana::ManaType;

// Great Furnace: {T}: Add {R}.
pub fn card() -> CardDefinition {
    CardDefinition::land(GREAT_FURNACE, "Great Furnace")
        .also_type(CardType::Artifact)
        .with_ability(Ability::tap_for_mana(ManaType::Red))
}
