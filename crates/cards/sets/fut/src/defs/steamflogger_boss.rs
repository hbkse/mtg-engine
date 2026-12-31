use crate::ids::STEAMFLOGGER_BOSS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Steamflogger Boss: Other Riggers you control get +1/+0 and have haste.
// If a Rigger you control would assemble a Contraption, it assembles two Contraptions instead.
pub fn card() -> CardDefinition {
    // The assemble replacement can never apply: Contraptions aren't in the
    // rules this engine plays (rule 701.45a), so only the first sentence is
    // written.
    let riggers = || {
        ObjectFilter::permanent()
            .subtype("Rigger")
            .you_control()
            .other()
    };
    CardDefinition::creature(
        STEAMFLOGGER_BOSS,
        "Steamflogger Boss",
        "{3}{R}",
        &["Goblin", "Rigger"],
        3,
        3,
    )
    .with_ability(Ability::anthem(riggers(), 1, 0))
    .with_ability(Ability::grant(riggers(), Keyword::Haste))
}
