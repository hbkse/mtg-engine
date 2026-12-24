use crate::helpers::*;
use crate::ids::COLOSSAL_COLLISION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Quantity};
use mtg_engine_core::target::TargetSpec;

// Colossal Collision: Put a +1/+1 counter on target creature you control. Then that creature deals damage equal to its power to target creature an opponent controls.
// Basic landcycling {2} ({2}, Discard this card: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(COLOSSAL_COLLISION, "Colossal Collision", "{3}{G}")
        .spell(
            vec![
                TargetSpec::creature().you_control(),
                TargetSpec::creature().opponent_controls(),
            ],
            Effect::seq(vec![plus_counter(0), deals_its(0, 1, Quantity::Power)]),
        )
        .with_ability(Ability::typecycling("Basic land", "{2}"))
}
