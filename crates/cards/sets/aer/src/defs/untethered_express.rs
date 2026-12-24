use crate::helpers::*;
use crate::ids::UNTETHERED_EXPRESS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Untethered Express: Trample
// Whenever this Vehicle attacks, put a +1/+1 counter on it.
// Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(UNTETHERED_EXPRESS, "Untethered Express", "{4}")
        .with_subtypes(&["Vehicle"])
        .with_pt(4, 4)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                plus_one_counter_on(Objects::This),
            )
            .with_text("Whenever this Vehicle attacks, put a +1/+1 counter on it."),
        )
        .with_ability(Ability::crew(1))
}
