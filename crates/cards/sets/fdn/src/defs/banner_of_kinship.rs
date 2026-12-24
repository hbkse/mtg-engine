use crate::helpers::*;
use crate::ids::BANNER_OF_KINSHIP;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Banner of Kinship: As this artifact enters, choose a creature type. This artifact enters with a fellowship counter on it for each creature you control of the chosen type. Creatures you control of the chosen type get +1/+1 for each fellowship counter on this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BANNER_OF_KINSHIP, "Banner of Kinship", "{5}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: named("fellowship"),
            count: Amount::Aggregate {
                over: Objects::Matching(creatures_you_control().chosen_type()),
                what: Aggregate::Count,
            },
            condition: None,
        }))
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: creatures_you_control().chosen_type(),
            power: Amount::Quantity {
                of: Objects::This,
                what: Quantity::Counters(named("fellowship")),
            },
            toughness: Amount::Quantity {
                of: Objects::This,
                what: Quantity::Counters(named("fellowship")),
            },
        }))
}
