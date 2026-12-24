use crate::helpers::*;
use crate::ids::GLISTENING_SPHERE;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::target::ObjectFilter;

// Glistening Sphere: This artifact enters tapped.
// When this artifact enters, proliferate.
// {T}: Add one mana of any color.
// Corrupted — {T}: Add three mana of any one color. Activate only if an opponent has three or more poison counters.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GLISTENING_SPHERE, "Glistening Sphere", "{3}")
        .with_ability(Ability::Static(StaticAbility::EntersTapped {
            filter: ObjectFilter::attached_self(),
        }))
        .with_ability(
            Ability::when_enters(Effect::Proliferate)
                .with_text("When this artifact enters, proliferate."),
        )
        .with_ability(tap_mana_ability(Effect::produce(ManaProduce::Choice {
            options: all_colors(),
            count: 1,
        })))
        .with_ability(Ability::Activated(ActivatedAbility {
            mana_ability: true,
            condition: Some(corrupted()),
            ..ActivatedAbility::new(
                vec![Cost::Tap],
                vec![],
                Effect::produce(ManaProduce::Choice {
                    options: all_colors(),
                    count: 3,
                }),
            )
        }))
}
