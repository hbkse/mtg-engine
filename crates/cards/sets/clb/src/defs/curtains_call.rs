use crate::ids::CURTAINS_CALL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Curtains' Call: Undaunted (This spell costs {1} less to cast for each opponent.)
// Destroy two target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CURTAINS_CALL, "Curtains' Call", "{5}{B}")
        .with_ability(Ability::undaunted())
        .spell(
            vec![TargetSpec::creature().exactly(Amount::Fixed(2))],
            Effect::Destroy(Objects::EachTarget),
        )
}
