use crate::ids::TREE_OF_TALES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::mana::ManaType;

// Tree of Tales: {T}: Add {G}.
pub fn card() -> CardDefinition {
    CardDefinition::land(TREE_OF_TALES, "Tree of Tales")
        .also_type(CardType::Artifact)
        .with_ability(Ability::tap_for_mana(ManaType::Green))
}
