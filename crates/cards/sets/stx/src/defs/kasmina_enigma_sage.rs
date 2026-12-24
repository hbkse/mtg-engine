use crate::helpers::*;
use crate::ids::KASMINA_ENIGMA_SAGE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, SharedQuality};

// Kasmina, Enigma Sage: Each other planeswalker you control has the loyalty abilities of Kasmina.
// +2: Scry 1.
// −X: Create a 0/0 green and blue Fractal creature token. Put X +1/+1 counters on it.
// −8: Search your library for an instant or sorcery card that shares a color with this planeswalker, exile that card, then shuffle. You may cast that card without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        KASMINA_ENIGMA_SAGE,
        "Kasmina, Enigma Sage",
        "{1}{G}{U}",
        "Kasmina",
        2,
    )
    .legendary()
    .with_ability(Ability::Static(
        StaticAbility::has_abilities_of(ObjectFilter::attached_self(), false).given_to(
            ObjectFilter::permanent()
                .with_type(CardType::Planeswalker)
                .you_control()
                .other(),
        ),
    ))
    .with_ability(Ability::loyalty(2, vec![], Effect::scry(1)).with_text("+2: Scry 1."))
    .with_ability(
        Ability::loyalty_minus_x(
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("stx", token_ids::FRACTAL), 1).named("created"),
                Effect::PutCounters {
                    on: Objects::named("created"),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::X,
                },
            ]),
        )
        .with_text("−X: Create a 0/0 green and blue Fractal creature token. Put X +1/+1 counters on it."),
    )
    .with_ability(
        Ability::loyalty(
            -8,
            vec![],
            // Rule 105.1: "this planeswalker" is the one whose ability it
            // is (another planeswalker using Kasmina's ability: its colors).
            Effect::seq(vec![
                Effect::search_library(
                    ObjectFilter::card_in_library()
                        .any_type(&[CardType::Instant, CardType::Sorcery])
                        .shares(SharedQuality::Color, ObjectFilter::attached_self()),
                    1,
                    CardDestination::Exile,
                ).named("found"),
                Effect::may_cast(Objects::named("found"), true),
            ]),
        )
        .with_text("−8: Search your library for an instant or sorcery card that shares a color with this planeswalker, exile that card, then shuffle. You may cast that card without paying its mana cost."),
    )
}
