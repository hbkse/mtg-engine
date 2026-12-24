use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaCost;

/// A Clue token (rule 111.10f): a colorless Clue artifact token with
/// "{2}, Sacrifice this token: Draw a card."
pub fn token() -> CardDefinition {
    CardDefinition::artifact_token("Clue", &["Clue"]).with_ability(
        Ability::activated(
            vec![
                Cost::Mana(ManaCost::parse("{2}").unwrap()),
                Cost::SacrificeThis,
            ],
            vec![],
            Effect::draw(1),
        )
        .with_text("{2}, Sacrifice this token: Draw a card."),
    )
}
