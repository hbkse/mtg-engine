use crate::ids::FALSE_CURE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::*;

// False Cure: Until end of turn, whenever a player gains life, that player loses 2 life for each 1 life they gained.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FALSE_CURE, "False Cure", "{B}{B}").spell(
        vec![],
        Effect::delayed(
            DelayedAt::WheneverThisTurn(Box::new(Trigger::gains_life(Who::Any, false))),
            Effect::LoseLife {
                player: PlayerRef::Triggering,
                amount: Amount::Scaled(Box::new(Amount::EventAmount), 2),
            },
        ),
    )
}
