use crate::ids::LAST_BREATH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Last Breath: Exile target creature with power 2 or less. Its controller gains 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LAST_BREATH, "Last Breath", "{1}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().max_power(2))],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)),
            Effect::GainLife {
                player: PlayerRef::ControllerOfTarget(0),
                amount: Amount::Fixed(4),
            },
        ]),
    )
}
