use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaCost;

/// A Blood token (rule 111.10g): a colorless Blood artifact token with
/// "{1}, {T}, Discard a card, Sacrifice this token: Draw a card."
pub fn token() -> CardDefinition {
    CardDefinition::artifact_token("Blood", &["Blood"]).with_ability(
        Ability::activated(
            vec![
                Cost::Mana(ManaCost::parse("{1}").unwrap()),
                Cost::Tap,
                Cost::DiscardCard,
                Cost::SacrificeThis,
            ],
            vec![],
            Effect::draw(1),
        )
        .with_text("{1}, {T}, Discard a card, Sacrifice this token: Draw a card."),
    )
}
