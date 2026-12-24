use crate::helpers::*;
use crate::ids::IMMORAL_BARGAIN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Immoral Bargain: As an additional cost to cast this spell, sacrifice X creatures.
// Destroy X target nonland permanents.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(IMMORAL_BARGAIN, "Immoral Bargain", "{1}{B}{G}")
        // Rules 107.3a / 601.2b / 701.21a: X announced as it's cast.
        .with_ability(Ability::AdditionalCost(Cost::SacrificeX(
            ObjectFilter::creature(),
        )))
        .spell(
            vec![TargetSpec::object(nonland_permanent()).exactly(Amount::X)],
            Effect::Destroy(Objects::EachTarget),
        )
}
