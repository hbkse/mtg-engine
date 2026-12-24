use crate::ids::SQUEES_TOY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::TargetSpec;

// Squee's Toy: {T}: Prevent the next 1 damage that would be dealt to target creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SQUEES_TOY, "Squee's Toy", "{1}").with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::prevent_next_damage_to_target(0, Amount::Fixed(1)),
        )
        .with_text(
            "{T}: Prevent the next 1 damage that would be dealt to target creature this turn.",
        ),
    )
}
