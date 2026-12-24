use crate::helpers::*;
use crate::ids::SPHERE_OF_THE_SUNS;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce};
use mtg_engine_core::target::ObjectFilter;

// Sphere of the Suns: This artifact enters tapped and with three charge counters on it.
// {T}, Remove a charge counter from this artifact: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SPHERE_OF_THE_SUNS, "Sphere of the Suns", "{2}")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: named("charge"),
            count: Amount::Fixed(3),
            condition: None,
        }))
        .with_ability(Ability::mana_ability(
            vec![
                Cost::Tap,
                Cost::RemoveCounters {
                    counter: named("charge"),
                    count: 1,
                },
            ],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
        ))
}
