use crate::ids::SPECIES_8472;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Species 8472: Strange new worlds — When this creature enters, you gain life equal to the number of differently named lands you control.
// This creature can't be blocked by artifact creatures.
// This creature can't be the target of abilities from artifact sources your opponents control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPECIES_8472,
        "Species 8472",
        "{4}{G}{G}",
        &["Insect", "Beast"],
        7,
        5,
    )
    .with_ability(
        Ability::when_enters(Effect::GainLife {
            player: mtg_engine_core::effect::PlayerRef::Controller,
            amount: Amount::Aggregate {
                over: Objects::Matching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                ),
                what: Aggregate::DistinctNames,
            },
        })
        .with_text("Strange new worlds — When this creature enters, you gain life equal to the number of differently named lands you control."),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(
            ObjectFilter::creature().with(mtg_engine_core::target::Predicate::Type(vec![
                CardType::Artifact,
            ])),
        ),
    }))
    .with_ability(Ability::Static(StaticAbility::CantBeTargeted {
        filter: ObjectFilter::attached_self(),
        spells: None,
        abilities: Some(
            ObjectFilter::in_zone(FilterZone::Any)
                .with_type(CardType::Artifact)
                .opponent_controls(),
        ),
    }))
}
