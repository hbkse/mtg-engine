use crate::helpers::*;
use crate::ids::MOBILE_GARRISON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mobile Garrison: Whenever this Vehicle attacks, untap another target artifact or creature you control.
// Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MOBILE_GARRISON, "Mobile Garrison", "{3}")
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 4)
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(artifact_or_creature().you_control().other())],
                Effect::Untap(Objects::Target(0)),
            )
            .with_text("Whenever this Vehicle attacks, untap another target artifact or creature you control."),
        )
        .with_ability(Ability::crew(2))
}
