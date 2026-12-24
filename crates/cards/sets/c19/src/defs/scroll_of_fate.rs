use crate::ids::SCROLL_OF_FATE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Scroll of Fate: {T}: Manifest a card from your hand. (Put that card onto the battlefield face down as a 2/2 creature. Turn it face up any time for its mana cost if it's a creature card.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SCROLL_OF_FATE, "Scroll of Fate", "{3}").with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::choose_objects(
                    PlayerRef::Controller,
                    ObjectFilter::card_in_hand().you_own(),
                    1,
                )
                .named("chosen"),
                // Rule 701.40a.
                Effect::manifest(Objects::named("chosen")),
            ]),
        )
        .with_text("{T}: Manifest a card from your hand."),
    )
}
