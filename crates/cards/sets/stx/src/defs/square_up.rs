use crate::ids::SQUARE_UP;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Square Up: Target creature has base power and toughness 4/4 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SQUARE_UP, "Square Up", "{1}{G/U}").spell(
        vec![TargetSpec::creature()],
        Effect::set_base_power_toughness(
            Objects::Target(0),
            Amount::Fixed(4),
            Amount::Fixed(4),
            true,
        ),
    )
}
