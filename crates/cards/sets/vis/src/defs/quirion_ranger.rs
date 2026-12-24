use crate::ids::QUIRION_RANGER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Quirion Ranger: Return a Forest you control to its owner's hand: Untap target creature. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QUIRION_RANGER,
        "Quirion Ranger",
        "{G}",
        &["Elf", "Ranger"],
        1,
        1,
    )
    .with_ability(
        Ability::activated_once_per_turn(
            vec![Cost::return_permanent(
                ObjectFilter::permanent().subtype("Forest").you_control(),
            )],
            vec![TargetSpec::creature()],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("Return a Forest you control to its owner's hand: Untap target creature. Activate only once each turn."),
    )
}
