use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType};

/// A Powerstone token: a colorless Powerstone artifact token with "{T}: Add
/// {C}. This mana can't be spent to cast a nonartifact spell." (rule 106.6).
pub fn token() -> CardDefinition {
    CardDefinition::artifact_token("Powerstone", &["Powerstone"]).with_ability(Ability::Activated(
        ActivatedAbility {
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
        },
    ))
}
