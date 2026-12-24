use crate::ids::COAT_OF_ARMS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Objects};
use mtg_engine_core::target::{ObjectFilter, SharedQuality};

// Coat of Arms: Each creature gets +1/+1 for each other creature on the battlefield that shares at least one creature type with it. (For example, if two Goblin Warriors and a Goblin Shaman are on the battlefield, each gets +2/+2.)
pub fn card() -> CardDefinition {
    // Rule 611.3a: "it" is each creature the effect applies to.
    let others_sharing = Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::creature().not_affected().shares(
            SharedQuality::CreatureType,
            ObjectFilter::creature().affected(),
        )),
        what: Aggregate::Count,
    };
    CardDefinition::artifact(COAT_OF_ARMS, "Coat of Arms", "{5}").with_ability(Ability::Static(
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::creature(),
            power: others_sharing.clone(),
            toughness: others_sharing,
        },
    ))
}
