use crate::helpers::*;
use crate::ids::EYE_OF_SINGULARITY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Eye of Singularity: When this enchantment enters, destroy each permanent with the same name as another permanent, except for basic lands. They can't be regenerated.
// Whenever a permanent other than a basic land enters, destroy all other permanents with that name. They can't be regenerated.
pub fn card() -> CardDefinition {
    let not_basic_land = || {
        ObjectFilter::permanent().except(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .supertype(Supertype::Basic),
        )
    };
    CardDefinition::enchantment(EYE_OF_SINGULARITY, "Eye of Singularity", "{3}{W}")
        .with_supertype(Supertype::World)
        .with_ability(
            Ability::when_enters(Effect::destroy_no_regeneration(Objects::Matching(
                not_basic_land().amount_for_it_at_least(
                    count(ObjectFilter::permanent().same_name_as(Objects::Affected)),
                    2,
                ),
            )))
            .with_text("When this enchantment enters, destroy each permanent with the same name as another permanent, except for basic lands. They can't be regenerated."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::enters(not_basic_land()),
                vec![],
                Effect::destroy_no_regeneration(Objects::Matching(
                    ObjectFilter::permanent()
                        .same_name_as(Objects::Triggering)
                        .other_than(Objects::Triggering),
                )),
            )
            .with_text("Whenever a permanent other than a basic land enters, destroy all other permanents with that name. They can't be regenerated."),
        )
}
