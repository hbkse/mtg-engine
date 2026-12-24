use crate::ids::UNDEAD_EXECUTIONER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Undead Executioner: When this creature dies, you may have target creature get -2/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNDEAD_EXECUTIONER,
        "Undead Executioner",
        "{3}{B}",
        &["Zombie"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::creature()],
            Effect::Optional {
                effect: Box::new(Effect::pump(0, -2, -2)),
            },
        )
        .with_text(
            "When this creature dies, you may have target creature get -2/-2 until end of turn.",
        ),
    )
}
