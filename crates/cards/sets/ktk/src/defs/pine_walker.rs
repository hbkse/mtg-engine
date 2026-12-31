use crate::helpers::*;
use crate::ids::PINE_WALKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind};

// Pine Walker: Morph {4}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// Whenever this creature or another creature you control is turned face up, untap that creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PINE_WALKER, "Pine Walker", "{3}{G}{G}", &["Elemental"], 5, 5)
    .with_ability(Ability::morph("{4}{G}"))
    .with_ability(
        Ability::triggered(
            Trigger::On(EventFilter::new(EventKind::TurnedFaceUp).object(this_or(creatures_you_control()))),
            vec![],
            Effect::Untap(Objects::Triggering),
        )
        .with_text("Whenever this creature or another creature you control is turned face up, untap that creature."),
    )
}
