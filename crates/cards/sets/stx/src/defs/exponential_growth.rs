use crate::ids::EXPONENTIAL_GROWTH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Exponential Growth: Until end of turn, double target creature's power X times.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EXPONENTIAL_GROWTH, "Exponential Growth", "{X}{X}{G}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::Repeat {
            times: Amount::X,
            effect: Box::new(Effect::double_power(Objects::Target(0))),
        },
    )
}
