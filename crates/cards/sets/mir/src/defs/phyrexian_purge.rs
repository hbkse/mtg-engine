use crate::ids::PHYREXIAN_PURGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Phyrexian Purge: This spell costs 3 life more to cast for each target.
// Destroy any number of target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PHYREXIAN_PURGE, "Phyrexian Purge", "{2}{B}{R}")
        .with_ability(Ability::AdditionalCost(Cost::PayLifeAmount(
            Amount::Scaled(Box::new(Amount::TargetsChosen), 3),
        )))
        .spell(
            vec![TargetSpec::creature().any_number()],
            Effect::Destroy(Objects::EachTarget),
        )
}
