use crate::ids::ARBOR_ELF;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Arbor Elf: {T}: Untap target Forest.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ARBOR_ELF, "Arbor Elf", "{G}", &["Elf", "Druid"], 1, 1).with_ability(
        // Not a mana ability (rule 605.1a: it has a target).
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Forest"),
            )],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("{T}: Untap target Forest."),
    )
}
