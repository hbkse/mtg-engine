use crate::helpers::*;
use crate::ids::CENTAUR_OMENREADER;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Centaur Omenreader: As long as this creature is tapped, creature spells you cast cost {2} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CENTAUR_OMENREADER,
        "Centaur Omenreader",
        "{3}{G}",
        &["Centaur", "Shaman"],
        3,
        3,
    )
    .with_supertype(Supertype::Snow)
    .with_ability(self_static(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::attached_self().tapped(true),
        },
        StaticAbility::CostReduction {
            spells: ObjectFilter::spell().with_type(CardType::Creature),
            amount: 2,
            per: None,
        },
    ))
}
