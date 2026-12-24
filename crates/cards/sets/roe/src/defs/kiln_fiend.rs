use crate::helpers::*;
use crate::ids::KILN_FIEND;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Kiln Fiend: Whenever you cast an instant or sorcery spell, this creature gets +3/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KILN_FIEND,
        "Kiln Fiend",
        "{1}{R}",
        &["Elemental", "Beast"],
        1,
        2,
    )
    .with_ability(
        Ability::triggered(you_cast_instant_or_sorcery(), vec![], Effect::pump_self(3, 0))
            .with_text("Whenever you cast an instant or sorcery spell, this creature gets +3/+0 until end of turn."),
    )
}
