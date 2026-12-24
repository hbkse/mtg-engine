use crate::ids::PSYCHIC_STRIKE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Psychic Strike: Counter target spell. Its controller mills two cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PSYCHIC_STRIKE, "Psychic Strike", "{1}{U}{B}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            Effect::counter(0),
            Effect::Mill {
                player: PlayerRef::ControllerOfTarget(0),
                count: Amount::Fixed(2),
            },
        ]),
    )
}
