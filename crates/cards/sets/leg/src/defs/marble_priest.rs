use crate::ids::MARBLE_PRIEST;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Marble Priest: All Walls able to block this creature do so.
// Prevent all combat damage that would be dealt to this creature by Walls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MARBLE_PRIEST, "Marble Priest", "{5}", &["Cleric"], 3, 3)
        .also_type(CardType::Artifact)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::creature().subtype("Wall"),
            restriction: Restriction::BlocksEachIfAble(ObjectFilter::attached_self()),
        }))
        .with_ability(Ability::Static(StaticAbility::Prevent {
            then: None,
            combat: Some(true),
            to: Some(ObjectFilter::attached_self()),
            from: Some(ObjectFilter::creature().subtype("Wall")),
            to_player: None,
            amount: Default::default(),
        }))
}
