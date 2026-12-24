use crate::ids::MISFORTUNES_GAIN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Misfortune's Gain: Destroy target creature. Its owner gains 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MISFORTUNES_GAIN, "Misfortune's Gain", "{3}{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::GainLife {
                player: PlayerRef::OwnerOfTarget(0),
                amount: Amount::Fixed(4),
            },
        ]),
    )
}
