use crate::ids::HEARTS_ON_FIRE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Hearts on Fire: One or two target creatures each get +2/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HEARTS_ON_FIRE, "Hearts on Fire", "{1}{R}").spell(
        vec![TargetSpec::creature(), TargetSpec::creature().optional()],
        Effect::Pump {
            what: Objects::EachTarget,
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(1),
        },
    )
}
