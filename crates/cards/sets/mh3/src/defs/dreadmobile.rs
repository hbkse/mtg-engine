use crate::helpers::*;
use crate::ids::DREADMOBILE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Dreadmobile: Menace
// {1}, Sacrifice another artifact or creature: Put a +1/+1 counter on this Vehicle.
// Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DREADMOBILE, "Dreadmobile", "{2}{B}")
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 3)
        .with_keywords(&[Keyword::Menace])
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}"),
                    Cost::SacrificeMatching(artifact_or_creature().you_control().other()),
                ],
                vec![],
                plus_one_counter(Objects::This),
            )
            .with_text(
                "{1}, Sacrifice another artifact or creature: Put a +1/+1 counter on this Vehicle.",
            ),
        )
        .with_ability(Ability::crew(1))
}
