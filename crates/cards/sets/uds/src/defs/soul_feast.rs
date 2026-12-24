use crate::helpers::*;
use crate::ids::SOUL_FEAST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Soul Feast: Target player loses 4 life and you gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SOUL_FEAST, "Soul Feast", "{3}{B}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![lose(4, PlayerRef::Target(0)), Effect::gain_life(4)]),
    )
}
