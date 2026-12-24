use crate::ids::RECKLESS_PANGOLIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Reckless Pangolin: Whenever this creature attacks, it gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RECKLESS_PANGOLIN,
        "Reckless Pangolin",
        "{2}{G}",
        &["Pangolin"],
        2,
        2,
    )
    .with_ability(
        Ability::when_attacks(Effect::pump_self(1, 1))
            .with_text("Whenever this creature attacks, it gets +1/+1 until end of turn."),
    )
}
