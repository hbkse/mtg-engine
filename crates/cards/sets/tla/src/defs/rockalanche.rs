use crate::helpers::land_you_control;
use crate::ids::ROCKALANCHE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Rockalanche: Earthbend X, where X is the number of Forests you control.
// Flashback {5}{G}
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ROCKALANCHE, "Rockalanche", "{2}{G}")
        .with_subtypes(&["Lesson"])
        .spell(
            vec![land_you_control()],
            Effect::earthbend_by(
                0,
                Amount::Aggregate {
                    over: Objects::Matching(
                        ObjectFilter::permanent().subtype("Forest").you_control(),
                    ),
                    what: Aggregate::Count,
                },
            ),
        )
        .with_ability(Ability::flashback("{5}{G}"))
}
