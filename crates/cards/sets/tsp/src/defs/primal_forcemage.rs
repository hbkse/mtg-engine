use crate::ids::PRIMAL_FORCEMAGE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Primal Forcemage: Whenever another creature you control enters, that creature gets +3/+3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRIMAL_FORCEMAGE,
        "Primal Forcemage",
        "{2}{G}",
        &["Elf", "Shaman"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::creature().you_control().other()),
            vec![],
            Effect::pump(Objects::Triggering, 3, 3),
        )
        .with_text("Whenever another creature you control enters, that creature gets +3/+3 until end of turn."),
    )
}
