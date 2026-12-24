use crate::helpers::*;
use crate::ids::CAPTAIN_AMERICAS_MOTORCYCLE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Captain America's Motorcycle: Flash
// When this Vehicle enters, target creature or Vehicle gets +2/+0 until end of turn.
// Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        CAPTAIN_AMERICAS_MOTORCYCLE,
        "Captain America's Motorcycle",
        "{1}{R}",
    )
    .with_subtypes(&["Vehicle"])
    .with_pt(3, 1)
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creature_or_vehicle())],
            // A Vehicle that isn't a creature gets it too (rule 208.3a).
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::ModifyPowerToughness {
                    power: 2,
                    toughness: 0,
                },
            ),
        )
        .with_text(
            "When this Vehicle enters, target creature or Vehicle gets +2/+0 until end of turn.",
        ),
    )
    .with_ability(Ability::crew(1))
}
