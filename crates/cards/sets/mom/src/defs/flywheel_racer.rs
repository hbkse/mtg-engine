use crate::helpers::*;
use crate::ids::FLYWHEEL_RACER;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword::Vigilance};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, ManaProduce, Objects};
use mtg_engine_core::target::ObjectFilter;

// Flywheel Racer: Vigilance
// {T}: Add one mana of any color. Activate only if this permanent is a creature.
// Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(FLYWHEEL_RACER, "Flywheel Racer", "{2}")
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 2)
        .with_keywords(&[Vigilance])
        // Rule 605.1a: a mana ability.
        .with_ability(Ability::Activated(ActivatedAbility {
            mana_ability: true,
            condition: Some(Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::creature(),
            }),
            ..ActivatedAbility::new(
                vec![Cost::Tap],
                vec![],
                Effect::produce(ManaProduce::Choice {
                    options: all_colors(),
                    count: 1,
                }),
            )
        }))
        .with_ability(Ability::crew(1))
}
