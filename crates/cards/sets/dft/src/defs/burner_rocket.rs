use crate::helpers::*;
use crate::ids::BURNER_ROCKET;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Burner Rocket: Flash
// When this Vehicle enters, target creature you control gets +2/+0 and gains trample until end of turn.
// Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BURNER_ROCKET, "Burner Rocket", "{1}{R}")
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 1)
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(creatures_you_control())],
                Effect::seq(vec![
                    Effect::pump(0, 2, 0),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
                ]),
            )
            .with_text("When this Vehicle enters, target creature you control gets +2/+0 and gains trample until end of turn."),
        )
        .with_ability(Ability::crew(1))
}
