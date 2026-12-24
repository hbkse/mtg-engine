use crate::ids::HOLLOW_ONE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, Window};

// Hollow One: This spell costs {2} less to cast for each card you've cycled or discarded this turn.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(HOLLOW_ONE, "Hollow One", "{5}", &["Golem"], 4, 4)
        .also_type(CardType::Artifact)
        // Rule 118.7a.
        .with_ability(Ability::CostsLessBy(Amount::Scaled(
            Box::new(Amount::CountEvents {
                event: EventFilter::discarded(Who::You),
                window: Window::ThisTurn,
            }),
            2,
        )))
        .with_ability(Ability::cycling("{2}"))
}
