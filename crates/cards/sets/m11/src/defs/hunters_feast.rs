use crate::ids::HUNTERS_FEAST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Hunters' Feast: Any number of target players each gain 6 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HUNTERS_FEAST, "Hunters' Feast", "{3}{G}").spell(
        vec![TargetSpec::player().any_number()],
        Effect::GainLife {
            player: PlayerRef::EachTargetPlayer,
            amount: Amount::Fixed(6),
        },
    )
}
