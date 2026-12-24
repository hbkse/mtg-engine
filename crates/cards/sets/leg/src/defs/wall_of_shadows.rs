use crate::ids::WALL_OF_SHADOWS;
use mtg_engine_core::ability::{Ability, Keyword, PreventionAmount, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Wall of Shadows: Defender
// Prevent all damage that would be dealt to this creature by creatures it's blocking.
// This creature can't be the target of spells that can target only Walls or of abilities that can target only Walls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WALL_OF_SHADOWS,
        "Wall of Shadows",
        "{1}{B}{B}",
        &["Wall"],
        0,
        1,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(Ability::Static(StaticAbility::Prevent {
        combat: None,
        to: Some(ObjectFilter::attached_self()),
        to_player: None,
        from: Some(
            ObjectFilter::creature().with(Predicate::BeingBlockedBy(Box::new(
                ObjectFilter::attached_self(),
            ))),
        ),
        amount: PreventionAmount::All,
        then: None,
    }))
    .with_ability(Ability::Static(
        StaticAbility::CantBeTargetedByWhatTargetsOnly {
            filter: ObjectFilter::attached_self(),
            subtype: "Wall".into(),
        },
    ))
}
