use crate::helpers::*;
use crate::ids::FOOLISH_FATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Foolish Fate: Destroy target creature.
// Infusion — If you gained life this turn, that creature's controller loses 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FOOLISH_FATE, "Foolish Fate", "{2}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::when(
                gained_life_this_turn(),
                Effect::LoseLife {
                    player: PlayerRef::ControllerOfTarget(0),
                    amount: Amount::Fixed(3),
                },
            ),
        ]),
    )
}
