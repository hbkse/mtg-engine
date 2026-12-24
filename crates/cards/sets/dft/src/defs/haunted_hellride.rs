use crate::ids::HAUNTED_HELLRIDE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Haunted Hellride: Whenever you attack, target creature you control gets +1/+0 and gains deathtouch until end of turn. Untap it.
// Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(HAUNTED_HELLRIDE, "Haunted Hellride", "{1}{U}{B}")
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 3)
        .with_ability(
            Ability::triggered(
                Trigger::attack(Who::You, 1),
                vec![TargetSpec::object(ObjectFilter::creature().you_control())],
                Effect::seq(vec![
                    Effect::pump(0, 1, 0),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Deathtouch),
                    Effect::Untap(Objects::Target(0)),
                ]),
            )
            .with_text("Whenever you attack, target creature you control gets +1/+0 and gains deathtouch until end of turn. Untap it."),
        )
        .with_ability(Ability::crew(1))
}
