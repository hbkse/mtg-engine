use crate::ids::INSPIRING_BARD;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Inspiring Bard: When this creature enters, choose one —
// • Bardic Inspiration — Target creature gets +2/+2 until end of turn.
// • Song of Rest — You gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INSPIRING_BARD,
        "Inspiring Bard",
        "{3}{G}",
        &["Elf", "Bard"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (vec![TargetSpec::creature()], Effect::pump(0, 2, 2)),
                (vec![], Effect::gain_life(3)),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —\n• Bardic Inspiration — Target creature gets +2/+2 until end of turn.\n• Song of Rest — You gain 3 life."),
    )
}
