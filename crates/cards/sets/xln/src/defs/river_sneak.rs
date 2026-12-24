use crate::ids::RIVER_SNEAK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// River Sneak: This creature can't be blocked.
// Whenever another Merfolk you control enters, this creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIVER_SNEAK,
        "River Sneak",
        "{1}{U}",
        &["Merfolk", "Warrior"],
        1,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().subtype("Merfolk").you_control().other()),
            vec![],
            Effect::pump_self(1, 1),
        )
        .with_text("Whenever another Merfolk you control enters, this creature gets +1/+1 until end of turn."),
    )
}
