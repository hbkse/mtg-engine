use crate::ids::WHITE_LOTUS_TILE;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType::*;
use mtg_engine_core::target::ObjectFilter;

// White Lotus Tile: This artifact enters tapped.
// {T}: Add X mana of any one color, where X is the greatest number of creatures you control that have a creature type in common.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WHITE_LOTUS_TILE, "White Lotus Tile", "{4}")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::Activated(ActivatedAbility {
            // Rule 605.1a: no target, and it could add mana.
            mana_ability: true,
            ..ActivatedAbility::new(
                vec![Cost::Tap],
                vec![],
                Effect::produce(ManaProduce::ChoiceCounted {
                    options: vec![White, Blue, Black, Red, Green],
                    count: Amount::Aggregate {
                        over: Objects::Matching(ObjectFilter::creature().you_control()),
                        what: Aggregate::GreatestNumberSharingACreatureType,
                    },
                }),
            )
        }))
}
