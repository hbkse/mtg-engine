use crate::ids::INSIDIOUS_DREAMS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect, LibraryPosition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Insidious Dreams: As an additional cost to cast this spell, discard X cards.
// Search your library for X cards, then shuffle and put those cards on top in any order.
pub fn card() -> CardDefinition {
    CardDefinition::instant(INSIDIOUS_DREAMS, "Insidious Dreams", "{3}{B}")
        // Rules 107.3a / 601.2b: X announced as it's cast.
        .with_ability(Ability::AdditionalCost(Cost::DiscardX))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::Search {
                    filter: ObjectFilter::card_in_library(),
                    max: Amount::X,
                    together: vec![],
                    destination: CardDestination::Stay,
                    shuffle: true,
                }
                .named("found"),
                Effect::PutIntoLibrary {
                    what: Objects::named("found"),
                    position: LibraryPosition::TopInAnyOrder,
                },
            ]),
        )
}
