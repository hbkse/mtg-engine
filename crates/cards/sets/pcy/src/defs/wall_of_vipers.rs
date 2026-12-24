use crate::helpers::*;
use crate::ids::WALL_OF_VIPERS;
use mtg_engine_core::ability::{Ability, Activator, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Wall of Vipers: Defender
// {3}: Destroy this creature and target creature it's blocking. Any player may activate this ability.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WALL_OF_VIPERS, "Wall of Vipers", "{2}{B}", &["Snake", "Wall"], 2, 4)
        .with_keywords(&[Keyword::Defender])
        .with_ability(
            // Rule 602.1b: any player may activate it.
            Ability::activated(
                vec![mana("{3}")],
                vec![TargetSpec::object(
                    ObjectFilter::creature().attacking().in_combat_with_source(),
                )],
                // One instruction: both are destroyed at once.
                Effect::Destroy(Objects::Matching(ObjectFilter::permanent().any_of(vec![
                    ObjectFilter::attached_self(),
                    ObjectFilter::creature().with(Predicate::IsTarget(0)),
                ]))),
            )
            .activated_by(Activator::AnyPlayer)
            .with_text("{3}: Destroy this creature and target creature it's blocking. Any player may activate this ability."),
        )
}
