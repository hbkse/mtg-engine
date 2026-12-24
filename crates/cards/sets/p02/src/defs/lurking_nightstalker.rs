use crate::ids::LURKING_NIGHTSTALKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Lurking Nightstalker: Whenever this creature attacks, it gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LURKING_NIGHTSTALKER,
        "Lurking Nightstalker",
        "{B}{B}",
        &["Nightstalker"],
        1,
        1,
    )
    .with_ability(
        Ability::when_attacks(Effect::pump_self(2, 0))
            .with_text("Whenever this creature attacks, it gets +2/+0 until end of turn."),
    )
}
