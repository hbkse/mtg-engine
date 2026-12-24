use crate::helpers::*;
use crate::ids::ROWDY_CREW;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Rowdy Crew: Trample
// When this creature enters, draw three cards, then discard two cards at random. If two cards that share a card type are discarded this way, put two +1/+1 counters on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROWDY_CREW,
        "Rowdy Crew",
        "{2}{R}{R}",
        &["Human", "Pirate"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::draw(3),
            Effect::DiscardAtRandom {
                player: PlayerRef::Controller,
                count: Amount::Fixed(2),
            }.named("discarded"),
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::Aggregate {
                        // Wherever the discarded cards went (exile, by
                        // madness, 702.35a).
                        over: Objects::Matching(
                            ObjectFilter::in_zone(FilterZone::Any).among(Objects::named("discarded")),
                        ),
                        what: Aggregate::GreatestNumberSharingACardType,
                    },
                    n: 2,
                },
                plus_one(Objects::This, 2),
            ),
        ]))
        .with_text("When this creature enters, draw three cards, then discard two cards at random. If two cards that share a card type are discarded this way, put two +1/+1 counters on this creature."),
    )
}
