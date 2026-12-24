use crate::ids::BRAMBLE_CREEPER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Bramble Creeper: Whenever this creature attacks, it gets +5/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRAMBLE_CREEPER,
        "Bramble Creeper",
        "{4}{G}",
        &["Elemental"],
        0,
        3,
    )
    .with_ability(
        Ability::when_attacks(Effect::pump_self(5, 0))
            .with_text("Whenever this creature attacks, it gets +5/+0 until end of turn."),
    )
}
