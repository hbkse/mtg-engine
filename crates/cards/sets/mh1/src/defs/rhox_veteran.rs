use crate::helpers::*;
use crate::ids::RHOX_VETERAN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Rhox Veteran: Battle cry (Whenever this creature attacks, each other attacking creature gets +1/+0 until end of turn.)
// Whenever this creature attacks, tap target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RHOX_VETERAN,
        "Rhox Veteran",
        "{3}{W}",
        &["Rhino", "Soldier"],
        2,
        4,
    )
    .with_ability(Ability::battle_cry())
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(opponents_creature())],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("Whenever this creature attacks, tap target creature an opponent controls."),
    )
}
