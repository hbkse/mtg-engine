use crate::helpers::*;
use crate::ids::SLIME_AGAINST_HUMANITY;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Slime Against Humanity: Create a 0/0 green Ooze creature token with trample. Put X +1/+1 counters on it, where X is two plus the total number of cards you own in exile and in your graveyard that are Oozes or are named Slime Against Humanity.
// A deck can have any number of cards named Slime Against Humanity.
pub fn card() -> CardDefinition {
    let cards_in = |zone: FilterZone| {
        vec![
            ObjectFilter::in_zone(zone).you_own().subtype("Ooze"),
            ObjectFilter::in_zone(zone)
                .you_own()
                .named("Slime Against Humanity"),
        ]
    };
    let mut filters = cards_in(FilterZone::Exile);
    filters.extend(cards_in(FilterZone::Graveyard));
    CardDefinition::sorcery(SLIME_AGAINST_HUMANITY, "Slime Against Humanity", "{2}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens(token("mkm", token_ids::OOZE_0_0_GREEN), 1).named("created"),
            Effect::PutCounters {
                on: Objects::named("created"),
                counter: CounterKind::PlusOnePlusOne,
                count: mtg_engine_core::effect::Amount::Plus(
                    Box::new(count(
                        ObjectFilter::in_zone(FilterZone::Any).any_of(filters),
                    )),
                    2,
                ),
            },
        ]),
    )
}
