use crate::helpers::*;
use crate::ids::GORGING_VULTURE;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::{CardDefinition, CardType::Creature};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Gorging Vulture: Flying
// When this creature enters, mill four cards. You gain 1 life for each creature card milled this way. (To mill four cards, put the top four cards of your library into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GORGING_VULTURE,
        "Gorging Vulture",
        "{2}{B}",
        &["Bird"],
        2,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(
        // Rule 701.17a: the milled cards are the ones just moved.
        Ability::when_enters(Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(4),
            }.named("milled"),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: count(
                    ObjectFilter::in_zone(FilterZone::Any)
                        .with_type(Creature)
                        .among(Objects::named("milled")),
                ),
            },
        ]))
        .with_text("When this creature enters, mill four cards. You gain 1 life for each creature card milled this way."),
    )
}
