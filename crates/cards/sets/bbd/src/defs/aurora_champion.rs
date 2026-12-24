use crate::helpers::control_at_least;
use crate::ids::AURORA_CHAMPION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Aurora Champion: Whenever this creature attacks, if your team controls another Warrior, tap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AURORA_CHAMPION,
        "Aurora Champion",
        "{2}{W}",
        &["Elf", "Warrior"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_attacks(),
            control_at_least(
                ObjectFilter::permanent()
                    .subtype("Warrior")
                    .you_control()
                    .other(),
                1,
            ),
            vec![TargetSpec::creature()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("Whenever this creature attacks, if your team controls another Warrior, tap target creature."),
    )
}
