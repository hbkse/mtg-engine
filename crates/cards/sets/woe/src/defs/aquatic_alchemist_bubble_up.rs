use crate::helpers::*;
use crate::ids::AQUATIC_ALCHEMIST_BUBBLE_UP;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::event::{EventFilter, EventPredicate};
use mtg_engine_core::target::TargetSpec;

// Aquatic Alchemist: Whenever you cast your first instant or sorcery spell each turn, this creature gets +2/+0 until end of turn.
// // Bubble Up: Put target instant or sorcery card from your graveyard on top of your library. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AQUATIC_ALCHEMIST_BUBBLE_UP,
        "Aquatic Alchemist",
        "{1}{U}",
        &["Elemental"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::cast(Who::You, instant_or_sorcery_spell())
                    .with(EventPredicate::Nth(1)),
            ),
            vec![],
            Effect::pump_self(2, 0),
        )
        .with_text("Whenever you cast your first instant or sorcery spell each turn, this creature gets +2/+0 until end of turn."),
    )
    .with_adventure(
        CardDefinition::sorcery(AQUATIC_ALCHEMIST_BUBBLE_UP, "Bubble Up", "{2}{U}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard())],
                Effect::PutIntoLibrary {
                    what: Objects::Target(0),
                    position: LibraryPosition::Top,
                },
            ),
    )
}
