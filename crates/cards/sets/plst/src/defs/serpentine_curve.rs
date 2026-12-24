use crate::helpers::*;
use crate::ids::SERPENTINE_CURVE;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Serpentine Curve: Create a 0/0 green and blue Fractal creature token. Put X +1/+1 counters on it, where X is one plus the total number of instant and sorcery cards you own in exile and in your graveyard.
pub fn card() -> CardDefinition {
    let cards = ObjectFilter::in_zone(FilterZone::Any)
        .you_own()
        .any_type(&[CardType::Instant, CardType::Sorcery])
        .any_of(vec![
            ObjectFilter::card_in_graveyard(),
            ObjectFilter::card_in_exile(),
        ]);
    CardDefinition::sorcery(SERPENTINE_CURVE, "Serpentine Curve", "{3}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens(token("stx", token_ids::FRACTAL), 1).named("created"),
            Effect::PutCounters {
                on: Objects::named("created"),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Plus(Box::new(count(cards)), 1),
            },
        ]),
    )
}
