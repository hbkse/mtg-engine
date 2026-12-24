use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaCost;

/// A Food token (rule 111.10b): "{2}, {T}, Sacrifice this token: You gain
/// 3 life."
pub fn token() -> CardDefinition {
    CardDefinition::artifact_token("Food", &["Food"]).with_ability(
        Ability::activated(
            vec![
                Cost::Mana(ManaCost::parse("{2}").unwrap()),
                Cost::Tap,
                Cost::SacrificeThis,
            ],
            vec![],
            Effect::gain_life(3),
        )
        .with_text("{2}, {T}, Sacrifice this token: You gain 3 life."),
    )
}
