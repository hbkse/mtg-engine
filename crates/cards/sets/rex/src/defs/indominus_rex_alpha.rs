use crate::helpers::*;
use crate::ids::INDOMINUS_REX_ALPHA;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Indominus Rex, Alpha: As Indominus Rex enters, discard any number of creature cards. It enters with a flying counter on it if a card discarded this way has flying. The same is true for first strike, double strike, deathtouch, hexproof, haste, indestructible, lifelink, menace, reach, trample, and vigilance.
// When Indominus Rex enters, draw a card for each counter on it.
pub fn card() -> CardDefinition {
    let discarded_with = |keyword: Keyword| Condition::Matches {
        what: Objects::Matching(
            ObjectFilter::in_zone(FilterZone::Any)
                .among(Objects::named("discarded"))
                .with_keyword(keyword),
        ),
        filter: ObjectFilter::in_zone(FilterZone::Any),
    };
    // Rules 614.1c, 122.1b.
    let mut as_enters = vec![Effect::DiscardObjects(Objects::named("chosen")).named("discarded")];
    for (keyword, counter) in [
        (Keyword::Flying, "flying"),
        (Keyword::FirstStrike, "first strike"),
        (Keyword::DoubleStrike, "double strike"),
        (Keyword::Deathtouch, "deathtouch"),
        (Keyword::Hexproof, "hexproof"),
        (Keyword::Haste, "haste"),
        (Keyword::Indestructible, "indestructible"),
        (Keyword::Lifelink, "lifelink"),
        (Keyword::Menace, "menace"),
        (Keyword::Reach, "reach"),
        (Keyword::Trample, "trample"),
        (Keyword::Vigilance, "vigilance"),
    ] {
        as_enters.push(Effect::when(
            discarded_with(keyword),
            put_counters(Objects::This, named(counter), 1),
        ));
    }
    CardDefinition::creature(
        INDOMINUS_REX_ALPHA,
        "Indominus Rex, Alpha",
        "{1}{U/B}{U/B}{G}{G}",
        &["Dinosaur", "Mutant"],
        6,
        6,
    )
    .legendary()
    // Rules 614.12a, 107.1c.
    .with_ability(Ability::as_enters_may_choose_any_number(
        ObjectFilter::card_in_hand()
            .you_own()
            .with_type(CardType::Creature),
        Effect::seq(as_enters),
    ))
    .with_ability(
        Ability::when_enters(Effect::DrawCards {
            player: PlayerRef::Controller,
            // Rule 608.2h: as it last existed, if it's gone.
            count: Amount::Quantity {
                of: Objects::This,
                what: Quantity::TotalCounters,
            },
        })
        .with_text("When Indominus Rex enters, draw a card for each counter on it."),
    )
}
