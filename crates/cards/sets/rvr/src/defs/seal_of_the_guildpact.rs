use crate::ids::SEAL_OF_THE_GUILDPACT;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Seal of the Guildpact: As this artifact enters, choose two colors.
// Each spell you cast costs {1} less to cast for each of the chosen colors it is.
pub fn card() -> CardDefinition {
    let less = |spells: ObjectFilter| {
        Ability::Static(StaticAbility::CostReduction {
            spells,
            amount: 1,
            per: None,
        })
    };
    CardDefinition::artifact(SEAL_OF_THE_GUILDPACT, "Seal of the Guildpact", "{5}")
        // Rule 614.12a: two different colors.
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::SecondColor))
        // One reduction for each of the chosen colors the spell is.
        .with_ability(less(ObjectFilter::spell().chosen_color()))
        .with_ability(less(ObjectFilter::spell().second_chosen_color()))
}
