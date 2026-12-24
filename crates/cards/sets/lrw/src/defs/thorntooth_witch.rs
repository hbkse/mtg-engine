use crate::ids::THORNTOOTH_WITCH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Thorntooth Witch: Whenever you cast a Treefolk spell, you may have target creature get +3/-3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THORNTOOTH_WITCH,
        "Thorntooth Witch",
        "{5}{B}",
        &["Treefolk", "Shaman"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().subtype("Treefolk")),
            vec![TargetSpec::creature()],
            Effect::Optional {
                effect: Box::new(Effect::pump(0, 3, -3)),
            },
        )
        .with_text("Whenever you cast a Treefolk spell, you may have target creature get +3/-3 until end of turn."),
    )
}
