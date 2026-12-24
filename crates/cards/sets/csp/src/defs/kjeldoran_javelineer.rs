use crate::ids::KJELDORAN_JAVELINEER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Kjeldoran Javelineer: Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// {T}: This creature deals damage equal to the number of age counters on it to target attacking or blocking creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KJELDORAN_JAVELINEER,
        "Kjeldoran Javelineer",
        "{W}",
        &["Human", "Soldier"],
        1,
        2,
    )
    .with_ability(Ability::cumulative_upkeep("{1}"))
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::age_counters(),
            },
        )
        .with_text("{T}: This creature deals damage equal to the number of age counters on it to target attacking or blocking creature."),
    )
}
