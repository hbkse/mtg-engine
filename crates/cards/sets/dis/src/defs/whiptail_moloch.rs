use crate::ids::WHIPTAIL_MOLOCH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Whiptail Moloch: When this creature enters, it deals 3 damage to target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WHIPTAIL_MOLOCH,
        "Whiptail Moloch",
        "{4}{R}",
        &["Lizard"],
        6,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().you_control()],
            Effect::damage(3, 0),
        )
        .with_text("When this creature enters, it deals 3 damage to target creature you control."),
    )
}
