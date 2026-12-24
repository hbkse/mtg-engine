use crate::ids::DIDNT_SAY_PLEASE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Didn't Say Please: Counter target spell. Its controller mills three cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DIDNT_SAY_PLEASE, "Didn't Say Please", "{1}{U}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            Effect::counter(0),
            Effect::Mill {
                player: PlayerRef::ControllerOfTarget(0),
                count: Amount::Fixed(3),
            },
        ]),
    )
}
