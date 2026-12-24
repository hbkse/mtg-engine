use crate::ids::HUSKBURSTER_SWARM;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Huskburster Swarm: This spell costs {1} less to cast for each creature card you own in exile and in your graveyard.
// Menace, deathtouch
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HUSKBURSTER_SWARM,
        "Huskburster Swarm",
        "{7}{B}",
        &["Elemental", "Insect"],
        6,
        6,
    )
    .with_ability(Ability::CostsLessBy(Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
            ObjectFilter::card_in_exile()
                .with_type(CardType::Creature)
                .you_own(),
            ObjectFilter::card_in_graveyard()
                .with_type(CardType::Creature)
                .you_own(),
        ])),
        what: Aggregate::Count,
    }))
    .with_keywords(&[Keyword::Menace, Keyword::Deathtouch])
}
