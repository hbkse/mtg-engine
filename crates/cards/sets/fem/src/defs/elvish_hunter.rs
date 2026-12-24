use crate::helpers::*;
use crate::ids::ELVISH_HUNTER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Elvish Hunter: {1}{G}, {T}: Target creature doesn't untap during its controller's next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELVISH_HUNTER,
        "Elvish Hunter",
        "{1}{G}",
        &["Elf", "Archer"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::doesnt_untap_during_next_untap_step(Objects::Target(0), None),
        )
        .with_text(
            "{1}{G}, {T}: Target creature doesn't untap during its controller's next untap step.",
        ),
    )
}
