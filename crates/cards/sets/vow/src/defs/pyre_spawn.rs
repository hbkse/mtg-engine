use crate::ids::PYRE_SPAWN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Pyre Spawn: When this creature dies, it deals 3 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PYRE_SPAWN, "Pyre Spawn", "{4}{R}{R}", &["Elemental"], 6, 4)
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::attached_self()),
                vec![TargetSpec::any_target()],
                Effect::damage(3, 0),
            )
            .with_text("When this creature dies, it deals 3 damage to any target."),
        )
}
