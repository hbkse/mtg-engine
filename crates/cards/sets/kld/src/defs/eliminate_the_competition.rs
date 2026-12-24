use crate::ids::ELIMINATE_THE_COMPETITION;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Eliminate the Competition: As an additional cost to cast this spell, sacrifice X creatures.
// Destroy X target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        ELIMINATE_THE_COMPETITION,
        "Eliminate the Competition",
        "{4}{B}",
    )
    // Rules 107.3a / 601.2b / 701.21a: X announced as it's cast.
    .with_ability(Ability::AdditionalCost(Cost::SacrificeX(
        ObjectFilter::creature(),
    )))
    .spell(
        vec![TargetSpec::creature().exactly(Amount::X)],
        Effect::Destroy(Objects::EachTarget),
    )
}
