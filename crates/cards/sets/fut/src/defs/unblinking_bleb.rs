use crate::ids::UNBLINKING_BLEB;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Unblinking Bleb: Morph {2}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// Whenever this creature or another permanent is turned face up, you may scry 2. (Look at the top two cards of your library, then put any number of them on the bottom and the rest on top in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNBLINKING_BLEB,
        "Unblinking Bleb",
        "{3}{U}",
        &["Illusion"],
        1,
        3,
    )
    .with_ability(Ability::morph("{2}{U}"))
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::TurnedFaceUp).object(ObjectFilter::permanent()),
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::scry(2)),
            },
        )
        .with_text(
            "Whenever this creature or another permanent is turned face up, you may scry 2.",
        ),
    )
}
