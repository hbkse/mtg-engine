use crate::ids::SOLAR_TIDE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Solar Tide: Choose one —
// • Destroy all creatures with power 2 or less.
// • Destroy all creatures with power 3 or greater.
// Entwine—Sacrifice two lands.
pub fn card() -> CardDefinition {
    let land = || Cost::SacrificeMatching(ObjectFilter::permanent().with_type(CardType::Land));
    CardDefinition::sorcery(SOLAR_TIDE, "Solar Tide", "{4}{W}{W}")
        .modal(vec![
            (
                vec![],
                Effect::Destroy(Objects::Matching(ObjectFilter::creature().max_power(2))),
            ),
            (
                vec![],
                Effect::Destroy(Objects::Matching(ObjectFilter::creature().min_power(3))),
            ),
        ])
        .with_ability(Ability::entwine_with(vec![land(), land()]))
}
