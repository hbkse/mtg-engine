use crate::helpers::*;
use crate::ids::HARMONIZED_TRIO_BRAINSTORM;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Harmonized Trio: {T}, Tap two untapped creatures you control: This creature becomes prepared. (While it's prepared, you may cast a copy of its spell. Doing so unprepares it.)
// // Brainstorm: Draw three cards, then put two cards from your hand on top of your library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HARMONIZED_TRIO_BRAINSTORM,
        "Harmonized Trio",
        "{U}",
        &["Merfolk", "Bard", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::tap_matching(creatures_you_control(), 2)],
            vec![],
            Effect::BecomePrepared(Objects::This),
        )
        .with_text("{T}, Tap two untapped creatures you control: This creature becomes prepared."),
    )
    .with_prepare_spell(
        CardDefinition::instant(HARMONIZED_TRIO_BRAINSTORM, "Brainstorm", "{U}").spell(
            vec![],
            Effect::seq(vec![
                Effect::draw(3),
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_hand().you_control(),
                    count: Amount::Fixed(2),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }
                .named("chosen"),
                Effect::PutIntoLibrary {
                    what: Objects::named("chosen"),
                    position: LibraryPosition::TopInAnyOrder,
                },
            ]),
        ),
    )
}
