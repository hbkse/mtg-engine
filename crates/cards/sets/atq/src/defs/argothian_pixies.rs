use crate::ids::ARGOTHIAN_PIXIES;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Argothian Pixies: This creature can't be blocked by artifact creatures.
// Prevent all damage that would be dealt to this creature by artifact creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARGOTHIAN_PIXIES,
        "Argothian Pixies",
        "{1}{G}",
        &["Faerie"],
        2,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(
            ObjectFilter::creature().with(Predicate::Type(vec![CardType::Artifact])),
        ),
    }))
    .with_ability(Ability::Static(StaticAbility::Prevent {
        then: None,
        combat: None,
        to: Some(ObjectFilter::attached_self()),
        from: Some(ObjectFilter::creature().with(Predicate::Type(vec![CardType::Artifact]))),
        to_player: None,
        amount: Default::default(),
    }))
}
