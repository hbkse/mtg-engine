use crate::ids::LUMBERING_MEGASLOTH;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Lumbering Megasloth: This spell costs {1} less to cast for each counter among players and permanents.
// Trample
// This creature enters tapped.
pub fn card() -> CardDefinition {
    // Rule 122.1: of every kind, whoever has them; one plus the other.
    let on_permanents = Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::permanent()),
        what: Aggregate::TotalCountersOfAllKinds,
    };
    CardDefinition::creature(
        LUMBERING_MEGASLOTH,
        "Lumbering Megasloth",
        "{10}{G}{G}",
        &["Sloth", "Mutant"],
        8,
        8,
    )
    .with_ability(Ability::CostsLessBy(Amount::Minus(
        Box::new(Amount::PlayerCountersOfAllKinds(PlayerRef::EachPlayer)),
        Box::new(Amount::Scaled(Box::new(on_permanents), -1)),
    )))
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::enters_tapped())
}
