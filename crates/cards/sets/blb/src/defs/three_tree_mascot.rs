use crate::ids::THREE_TREE_MASCOT;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaCost, ManaType};

// Three Tree Mascot: Changeling. {1}: Add one mana of any color. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THREE_TREE_MASCOT,
        "Three Tree Mascot",
        "{2}",
        &["Shapeshifter"],
        2,
        1,
    )
    .also_type(Artifact)
    .with_keywords(&[Changeling])
    .with_ability(Ability::Activated(ActivatedAbility {
        mana_ability: true,
        once_per_turn: true,
        ..ActivatedAbility::new(
            vec![Cost::Mana(ManaCost::parse("{1}").unwrap())],
            vec![],
            Effect::produce(ManaProduce::Choice {
                options: ManaType::ALL[..5].to_vec(),
                count: 1,
            }),
        )
    }))
}
