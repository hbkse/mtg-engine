use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaCost;

/// A colorless Shard enchantment token with "{2}, Sacrifice this
/// enchantment: Scry 1, then draw a card."
pub fn token() -> CardDefinition {
    let mut token = CardDefinition::artifact_token("Shard", &["Shard"]);
    token.types = vec![CardType::Enchantment];
    token.with_ability(
        Ability::activated(
            vec![
                Cost::Mana(ManaCost::parse("{2}").unwrap()),
                Cost::SacrificeThis,
            ],
            vec![],
            Effect::seq(vec![Effect::scry(1), Effect::draw(1)]),
        )
        .with_text("{2}, Sacrifice this enchantment: Scry 1, then draw a card."),
    )
}
