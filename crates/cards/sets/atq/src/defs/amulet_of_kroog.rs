use crate::helpers::*;
use crate::ids::AMULET_OF_KROOG;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::TargetSpec;

// Amulet of Kroog: {2}, {T}: Prevent the next 1 damage that would be dealt to any target this turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(AMULET_OF_KROOG, "Amulet of Kroog", "{2}").with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::prevent_next_damage_to_target(0, Amount::Fixed(1)),
        )
        .with_text(
            "{2}, {T}: Prevent the next 1 damage that would be dealt to any target this turn.",
        ),
    )
}
