use crate::helpers::*;
use crate::ids::RAKALITE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Rakalite: {2}: Prevent the next 1 damage that would be dealt to any target this turn. Return this artifact to its owner's hand at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(RAKALITE, "Rakalite", "{6}").with_ability(
        Ability::activated(
            vec![mana("{2}")],
            vec![TargetSpec::any_target()],
            Effect::seq(vec![
                Effect::prevent_next_damage_to_target(0, Amount::Fixed(1)),
                at_next_end_step(Effect::ReturnToHand(Objects::This)),
            ]),
        )
        .with_text("{2}: Prevent the next 1 damage that would be dealt to any target this turn. Return this artifact to its owner's hand at the beginning of the next end step."),
    )
}
