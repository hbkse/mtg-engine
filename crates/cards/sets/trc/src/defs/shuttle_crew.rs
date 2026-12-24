use crate::ids::SHUTTLE_CREW;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shuttle Crew: Flying (This creature can't be blocked except by creatures with flying or reach.)
// When this creature enters, it deals 4 damage to target tapped creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHUTTLE_CREW, "Shuttle Crew", "{2}{W}", &["Human", "Officer"], 1, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::creature().opponent_controls().tapped(true),
                )],
                Effect::damage(4, 0),
            )
            .with_text("When this creature enters, it deals 4 damage to target tapped creature an opponent controls."),
        )
}
