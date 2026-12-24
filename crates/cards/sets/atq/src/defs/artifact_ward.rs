use crate::ids::ARTIFACT_WARD;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate};

// Artifact Ward: Enchant creature
// Enchanted creature can't be blocked by artifact creatures.
// Prevent all damage that would be dealt to enchanted creature by artifact sources.
// Enchanted creature can't be the target of abilities from artifact sources.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ARTIFACT_WARD,
        "Artifact Ward",
        "{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantBeBlockedBy(
            ObjectFilter::creature().with(Predicate::Type(vec![CardType::Artifact])),
        ),
    }))
    .with_ability(Ability::Static(StaticAbility::Prevent {
        then: None,
        combat: None,
        to: Some(ObjectFilter::attached()),
        from: Some(ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact)),
        to_player: None,
        amount: Default::default(),
    }))
    .with_ability(Ability::Static(StaticAbility::CantBeTargeted {
        filter: ObjectFilter::attached(),
        spells: None,
        abilities: Some(ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact)),
    }))
}
