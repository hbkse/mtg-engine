use crate::ids::TRIBUTARY_VAULTER;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tributary Vaulter: Flying
// Whenever this creature becomes tapped, another target Merfolk you control gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRIBUTARY_VAULTER,
        "Tributary Vaulter",
        "{2}{W}",
        &["Merfolk", "Warrior"],
        1,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached_self()),
            vec![TargetSpec::object(
                ObjectFilter::permanent().you_control().subtype("Merfolk").other(),
            )],
            Effect::pump(0, 2, 0),
        )
        .with_text("Whenever this creature becomes tapped, another target Merfolk you control gets +2/+0 until end of turn."),
    )
}
