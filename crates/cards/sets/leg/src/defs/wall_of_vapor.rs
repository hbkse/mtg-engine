use crate::ids::WALL_OF_VAPOR;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Wall of Vapor: Defender
// Prevent all damage that would be dealt to this creature by creatures it's blocking.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WALL_OF_VAPOR, "Wall of Vapor", "{3}{U}", &["Wall"], 0, 1)
        .with_keywords(&[Keyword::Defender])
        .with_ability(Ability::Static(StaticAbility::Prevent {
            then: None,
            combat: None,
            to: Some(ObjectFilter::attached_self()),
            from: Some(
                ObjectFilter::creature().with(Predicate::BeingBlockedBy(Box::new(
                    ObjectFilter::attached_self(),
                ))),
            ),
            to_player: None,
            amount: Default::default(),
        }))
}
