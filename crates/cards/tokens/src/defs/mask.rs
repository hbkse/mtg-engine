use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

/// Mask: a white Aura enchantment token with enchant permanent and umbra
/// armor.
pub fn token() -> CardDefinition {
    let mut token = CardDefinition::artifact_token("Mask", &["Aura"]);
    token.types = vec![CardType::Enchantment];
    token.colors = vec![Color::White];
    token
        .with_ability(Ability::Enchant(ObjectFilter::permanent()))
        .with_ability(Ability::umbra_armor())
}
