use crate::helpers::*;
use crate::ids::CAPTAIN_JEAN_LUC_PICARD;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects};
use mtg_engine_core::mechanics::station::charge;
use mtg_engine_core::target::ObjectFilter;

// Captain Jean-Luc Picard: Other creatures you control get +1/+1.
// Whenever you cast a creature or Spacecraft spell, create a 1/1 red Officer creature token.
// Tap seven untapped Officers you control: Search your library for a Spacecraft card, put it onto the battlefield with seven charge counters on it, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAPTAIN_JEAN_LUC_PICARD,
        "Captain Jean-Luc Picard",
        "{2}{W}",
        &["Human", "Officer"],
        2,
        3,
    )
    .legendary()
    .with_ability(Ability::anthem(creatures_you_control().other(), 1, 1))
    .with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell().any_of(vec![
                    ObjectFilter::spell().with_type(CardType::Creature),
                    ObjectFilter::spell().subtype("Spacecraft"),
                ]),
            ),
            vec![],
            Effect::create_tokens(token("trk", token_ids::OFFICER), 1),
        )
        .with_text("Whenever you cast a creature or Spacecraft spell, create a 1/1 red Officer creature token."),
    )
    .with_ability(
        // Rule 302.6 restricts only {T} abilities: summoning-sick Officers
        // (and Picard himself) may be tapped for this cost.
        Ability::activated(
            vec![Cost::tap_matching(ObjectFilter::permanent()
                    .subtype("Officer")
                    .you_control()
                    .tapped(false), 7)],
            vec![],
            Effect::seq(vec![
                // Rule 701.23: revealed, it stays until it's put onto the
                // battlefield; the library is shuffled either way.
                Effect::search_library(
                    ObjectFilter::card_in_library().subtype("Spacecraft"),
                    1,
                    CardDestination::Stay,
                ).named("found"),
                Effect::PutOntoBattlefield {
                    what: Objects::named("found"),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![(charge(), Amount::Fixed(7))],
                },
            ]),
        )
        .with_text("Tap seven untapped Officers you control: Search your library for a Spacecraft card, put it onto the battlefield with seven charge counters on it, then shuffle."),
    )
}
