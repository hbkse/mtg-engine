use crate::tokens::mana_ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::ManaProduce;
use mtg_engine_core::mana::ManaType;

/// A Gold token: a colorless Gold artifact token with "Sacrifice this
/// token: Add one mana of any color."
pub fn token() -> CardDefinition {
    CardDefinition::artifact_token("Gold", &["Gold"]).with_ability(mana_ability(
        vec![Cost::SacrificeThis],
        ManaProduce::Choice {
            options: ManaType::ALL[..5].to_vec(),
            count: 1,
        },
    ))
}
