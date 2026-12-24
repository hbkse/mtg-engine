use crate::helpers::*;
use crate::ids::SHADOWED_CARAVEL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Shadowed Caravel: Whenever a creature you control explores, put a +1/+1 counter on this Vehicle.
// Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SHADOWED_CARAVEL, "Shadowed Caravel", "{2}")
        .with_subtypes(&["Vehicle"])
        .with_pt(2, 2)
        .with_ability(
            Ability::triggered(
                Trigger::explores(ObjectFilter::creature().you_control()),
                vec![],
                plus_one_counter(Objects::This),
            )
            .with_text(
                "Whenever a creature you control explores, put a +1/+1 counter on this Vehicle.",
            ),
        )
        .with_ability(Ability::crew(2))
}
