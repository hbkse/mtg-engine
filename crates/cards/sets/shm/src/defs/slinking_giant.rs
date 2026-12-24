use crate::ids::SLINKING_GIANT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Slinking Giant: Wither (This deals damage to creatures in the form of -1/-1 counters.)
// Whenever this creature blocks or becomes blocked, it gets -3/-0 until end of turn.
pub fn card() -> CardDefinition {
    let text = "Whenever this creature blocks or becomes blocked, it gets -3/-0 until end of turn.";
    CardDefinition::creature(
        SLINKING_GIANT,
        "Slinking Giant",
        "{2}{R}{R}",
        &["Giant", "Rogue"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Wither])
    // Rules 509.1h / 509.3c: once when it blocks, once when it becomes
    // blocked, however many creatures are involved.
    .with_ability(
        Ability::triggered(
            Trigger::Blocks {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                blocked: None,
            },
            vec![],
            Effect::pump_self(-3, 0),
        )
        .with_text(text),
    )
    .with_ability(
        Ability::triggered(
            Trigger::BecomesBlocked {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                by: None,
            },
            vec![],
            Effect::pump_self(-3, 0),
        )
        .with_text(text),
    )
}
