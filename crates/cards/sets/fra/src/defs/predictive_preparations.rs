use crate::helpers::*;
use crate::ids::PREDICTIVE_PREPARATIONS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Predictive Preparations: Put a +1/+1 counter on each of one or two target creatures.
// Flashback {3}{W}
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PREDICTIVE_PREPARATIONS, "Predictive Preparations", "{1}{W}")
        .spell(
            vec![TargetSpec::creature(), TargetSpec::creature().optional()],
            plus_one_counter(Objects::EachTarget),
        )
        .with_ability(Ability::flashback("{3}{W}"))
}
