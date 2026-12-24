use crate::ids::SIP_OF_HEMLOCK;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Sip of Hemlock: Destroy target creature. Its controller loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SIP_OF_HEMLOCK, "Sip of Hemlock", "{4}{B}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::LoseLife {
                player: PlayerRef::ControllerOfTarget(0),
                amount: Amount::Fixed(2),
            },
        ]),
    )
}
