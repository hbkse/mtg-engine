use crate::ids::DAYBREAK_CHARGER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Daybreak Charger: When this creature enters, target creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAYBREAK_CHARGER,
        "Daybreak Charger",
        "{1}{W}",
        &["Unicorn"],
        3,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::pump(0, 2, 0),
        )
        .with_text("When this creature enters, target creature gets +2/+0 until end of turn."),
    )
}
