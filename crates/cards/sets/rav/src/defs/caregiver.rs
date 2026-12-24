use crate::helpers::*;
use crate::ids::CAREGIVER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::TargetSpec;

// Caregiver: {W}, Sacrifice a creature: Prevent the next 1 damage that would be dealt to any target this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CAREGIVER, "Caregiver", "{W}", &["Human", "Cleric"], 1, 1)
        .with_ability(
            Ability::activated(
                vec![
                    mana("{W}"),
                    Cost::SacrificeMatching(mtg_engine_core::target::ObjectFilter::creature()),
                ],
                vec![TargetSpec::any_target()],
                Effect::prevent_next_damage_to_target(0, Amount::Fixed(1)),
            )
            .with_text(
                "{W}, Sacrifice a creature: Prevent the next 1 damage that would be dealt to any target this turn.",
            ),
        )
}
