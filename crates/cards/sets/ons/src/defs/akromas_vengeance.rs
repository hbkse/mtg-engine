use crate::ids::AKROMAS_VENGEANCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Akroma's Vengeance: Destroy all artifacts, creatures, and enchantments.
// Cycling {3} ({3}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(AKROMAS_VENGEANCE, "Akroma's Vengeance", "{4}{W}{W}")
        .spell(
            vec![],
            Effect::Destroy(Objects::Matching(ObjectFilter::permanent().any_type(&[
                CardType::Artifact,
                CardType::Creature,
                CardType::Enchantment,
            ]))),
        )
        .with_ability(Ability::cycling("{3}"))
}
