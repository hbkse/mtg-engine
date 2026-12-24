use crate::ids::TANDEM_TACTICS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Tandem Tactics: Up to two target creatures each get +1/+2 until end of turn. You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TANDEM_TACTICS, "Tandem Tactics", "{1}{W}").spell(
        vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::EachTarget,
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(2),
            },
            Effect::gain_life(2),
        ]),
    )
}
