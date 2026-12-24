use crate::ids::ANCIENT_DEN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::mana::ManaType;

// Ancient Den: {T}: Add {W}.
pub fn card() -> CardDefinition {
    CardDefinition::land(ANCIENT_DEN, "Ancient Den")
        .also_type(CardType::Artifact)
        .with_ability(Ability::tap_for_mana(ManaType::White))
}
