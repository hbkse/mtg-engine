use crate::ids::PATH_OF_PEACE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Path of Peace: Destroy target creature. Its owner gains 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PATH_OF_PEACE, "Path of Peace", "{3}{W}").spell(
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
