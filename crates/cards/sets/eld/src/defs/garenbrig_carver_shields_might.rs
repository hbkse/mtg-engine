use crate::ids::GARENBRIG_CARVER_SHIELDS_MIGHT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Garenbrig Carver:
// // Shield's Might: Target creature gets +2/+2 until end of turn. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GARENBRIG_CARVER_SHIELDS_MIGHT,
        "Garenbrig Carver",
        "{3}{G}",
        &["Human", "Warrior"],
        3,
        2,
    )
    .with_adventure(
        CardDefinition::instant(GARENBRIG_CARVER_SHIELDS_MIGHT, "Shield's Might", "{1}{G}")
            .with_subtypes(&["Adventure"])
            .spell(vec![TargetSpec::creature()], Effect::pump(0, 2, 2)),
    )
}
