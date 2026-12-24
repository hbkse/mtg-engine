use crate::helpers::*;
use crate::ids::ABSORB_VIS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Absorb Vis: Target player loses 4 life and you gain 4 life.
// Basic landcycling {1}{B} ({1}{B}, Discard this card: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ABSORB_VIS, "Absorb Vis", "{6}{B}")
        .spell(
            vec![TargetSpec::player()],
            Effect::seq(vec![lose(4, PlayerRef::Target(0)), Effect::gain_life(4)]),
        )
        .with_ability(Ability::typecycling("Basic land", "{1}{B}"))
}
