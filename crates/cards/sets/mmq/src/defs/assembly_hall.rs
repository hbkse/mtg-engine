use crate::helpers::*;
use crate::ids::ASSEMBLY_HALL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, SharedQuality};

// Assembly Hall: {4}, {T}: Reveal a creature card in your hand. Search your library for a card with the same name as that card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    let revealed = || ObjectFilter::in_zone(FilterZone::Hand).among(Objects::named("revealed"));
    CardDefinition::artifact(ASSEMBLY_HALL, "Assembly Hall", "{5}").with_ability(
        Ability::activated(
            vec![mana("{4}"), Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_hand()
                        .you_control()
                        .with_type(CardType::Creature),
                    count: Amount::Fixed(1),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }.named("chosen"),
                Effect::Reveal(Objects::named("chosen")).named("revealed"),
                // With no creature card to reveal, no card has the name to
                // find; the library is still searched and shuffled (609.3).
                Effect::search_library(
                    ObjectFilter::card_in_library().shares(SharedQuality::Name, revealed()),
                    1,
                    CardDestination::Hand,
                ),
            ]),
        )
        .with_text("{4}, {T}: Reveal a creature card in your hand. Search your library for a card with the same name as that card, reveal it, put it into your hand, then shuffle."),
    )
}
