use crate::tokens::mana_ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::ManaProduce;
use mtg_engine_core::mana::ManaType;

/// New Planet: a Planet land token with "{T}: Add one mana of any color."
pub fn token() -> CardDefinition {
    let mut token = CardDefinition::artifact_token("New Planet", &["Planet"]);
    token.types = vec![CardType::Land];
    token.with_ability(mana_ability(
        vec![Cost::Tap],
        ManaProduce::Choice {
            options: ManaType::ALL[..5].to_vec(),
            count: 1,
        },
    ))
}
