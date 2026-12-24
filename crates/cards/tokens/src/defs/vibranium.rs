use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType};

/// A Vibranium token: a colorless Vibranium artifact token with
/// indestructible and "{T}: Add
/// {C}. This mana can't be spent to cast a nonartifact spell." (rule 106.6).
pub fn token() -> CardDefinition {
    CardDefinition::artifact_token("Vibranium", &["Vibranium"])
        .with_keywords(&[Keyword::Indestructible])
        .with_ability(Ability::Activated(ActivatedAbility {
            mana_ability: true,
            ..ActivatedAbility::new(
                vec![Cost::Tap],
                vec![],
                Effect::ProduceMana {
                    mana: ManaProduce::Fixed(vec![ManaType::Colorless]),
                    restriction: Some(ManaRestriction::cant_cast_nonartifact_spells()),
                    rider: None,
                    persistent: false,
                },
            )
        }))
}
