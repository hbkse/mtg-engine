use crate::helpers::*;
use crate::ids::TINDER_WALL;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tinder Wall: Defender (This creature can't attack.)
// Sacrifice this creature: Add {R}{R}.
// {R}, Sacrifice this creature: It deals 2 damage to target creature it's blocking.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TINDER_WALL, "Tinder Wall", "{G}", &["Plant", "Wall"], 0, 3)
        .with_keywords(&[Keyword::Defender])
        .with_ability(mana_ability(
            vec![Cost::SacrificeThis],
            Effect::ProduceMana {
                mana: ManaProduce::Fixed(vec![ManaType::Red; 2]),
                restriction: None,
                rider: None,
                persistent: false,
            },
        ))
        .with_ability(
            Ability::activated(
                vec![mana("{R}"), Cost::SacrificeThis],
                vec![TargetSpec::object(
                    ObjectFilter::creature().attacking().in_combat_with_source(),
                )],
                Effect::damage(2, 0),
            )
            .with_text(
                "{R}, Sacrifice this creature: It deals 2 damage to target creature it's blocking.",
            ),
        )
}
