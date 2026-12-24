use crate::ids::FORTRESS_CYCLOPS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Fortress Cyclops: Whenever this creature attacks, it gets +3/+0 until end of turn.
// Whenever this creature blocks, it gets +0/+3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FORTRESS_CYCLOPS,
        "Fortress Cyclops",
        "{3}{R}{W}",
        &["Cyclops", "Soldier"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(Trigger::this_attacks(), vec![], Effect::pump_self(3, 0))
            .with_text("Whenever this creature attacks, it gets +3/+0 until end of turn."),
    )
    .with_ability(
        Ability::triggered(
            // Rule 509.3a: once, however many creatures it blocks.
            Trigger::Blocks {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                blocked: None,
            },
            vec![],
            Effect::pump_self(0, 3),
        )
        .with_text("Whenever this creature blocks, it gets +0/+3 until end of turn."),
    )
}
