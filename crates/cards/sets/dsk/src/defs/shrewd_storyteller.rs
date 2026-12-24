use crate::helpers::*;
use crate::ids::SHREWD_STORYTELLER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Shrewd Storyteller: Survival — At the beginning of your second main phase, if this creature is tapped, put a +1/+1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHREWD_STORYTELLER,
        "Shrewd Storyteller",
        "{1}{G}{W}",
        &["Human", "Survivor"],
        3,
        3,
    )
    .with_ability(survival(
        vec![TargetSpec::creature()],
        plus_one(Objects::Target(0), 1),
        "Survival — At the beginning of your second main phase, if this creature is tapped, put a +1/+1 counter on target creature.",
    ))
}
