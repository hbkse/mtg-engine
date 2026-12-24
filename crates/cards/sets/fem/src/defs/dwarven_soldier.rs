use crate::ids::DWARVEN_SOLDIER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Dwarven Soldier: Whenever this creature blocks or becomes blocked by one or more Orcs, this creature gets +0/+2 until end of turn.
// Rules 509.3a / 509.3c: once however many Orcs it blocks or is blocked by;
// 509.3f: judged as they block.
pub fn card() -> CardDefinition {
    let orc = ObjectFilter::creature().subtype("Orc");
    CardDefinition::creature(
        DWARVEN_SOLDIER,
        "Dwarven Soldier",
        "{1}{R}",
        &["Dwarf", "Soldier"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::Blocks {
                    what: ObjectFilter::attached_self(),
                    each_creature: false,
                    blocked: Some(orc.clone()),
                },
                Trigger::BecomesBlocked {
                    what: ObjectFilter::attached_self(),
                    each_creature: false,
                    by: Some(orc),
                },
            ]),
            vec![],
            Effect::pump_self(0, 2),
        )
        .with_text("Whenever this creature blocks or becomes blocked by one or more Orcs, this creature gets +0/+2 until end of turn."),
    )
}
