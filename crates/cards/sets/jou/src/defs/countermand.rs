use crate::ids::COUNTERMAND;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Countermand: Counter target spell. Its controller mills four cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(COUNTERMAND, "Countermand", "{2}{U}{U}").spell(
        vec![TargetSpec::object(ObjectFilter::spell())],
        Effect::seq(vec![
            Effect::Counter {
                target: Objects::Target(0),
                exile_instead: None,
            },
            // The spell's controller, even if it can't be countered.
            Effect::Mill {
                player: PlayerRef::ControllerOfTarget(0),
                count: Amount::Fixed(4),
            },
        ]),
    )
}
