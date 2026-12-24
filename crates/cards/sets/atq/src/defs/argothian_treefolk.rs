use crate::ids::ARGOTHIAN_TREEFOLK;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Argothian Treefolk: Prevent all damage that would be dealt to this creature by artifact sources.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARGOTHIAN_TREEFOLK,
        "Argothian Treefolk",
        "{3}{G}{G}",
        &["Treefolk"],
        3,
        5,
    )
    .with_ability(Ability::Static(StaticAbility::Prevent {
        then: None,
        combat: None,
        to: Some(ObjectFilter::attached_self()),
        from: Some(ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact)),
        to_player: None,
        amount: Default::default(),
    }))
}
