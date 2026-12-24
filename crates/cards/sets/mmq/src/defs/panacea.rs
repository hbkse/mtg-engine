use crate::helpers::*;
use crate::ids::PANACEA;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::TargetSpec;

// Panacea: {X}{X}, {T}: Prevent the next X damage that would be dealt to any target this turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PANACEA, "Panacea", "{4}").with_ability(
        Ability::activated(
            vec![mana("{X}{X}"), Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::prevent_next_damage_to_target(0, Amount::X),
        )
        .with_text(
            "{X}{X}, {T}: Prevent the next X damage that would be dealt to any target this turn.",
        ),
    )
}
