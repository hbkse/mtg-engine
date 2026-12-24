use crate::helpers::named;
use crate::ids::RAYAMI_FIRST_OF_THE_FALLEN;
use mtg_engine_core::ability::{Ability, Instead, Keyword, ProposedEvent, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Rayami, First of the Fallen: If a nontoken creature would die, exile that card with a blood counter on it instead.
// As long as an exiled creature card with a blood counter on it has flying, Rayami has flying. The same is true for first strike, double strike, deathtouch, haste, hexproof, indestructible, lifelink, menace, protection, reach, trample, and vigilance.
pub fn card() -> CardDefinition {
    let bled = || {
        ObjectFilter::card_in_exile()
            .with_type(CardType::Creature)
            .with_counter(named("blood"))
    };
    CardDefinition::creature(
        RAYAMI_FIRST_OF_THE_FALLEN,
        "Rayami, First of the Fallen",
        "{1}{B}{G}{U}",
        &["Vampire"],
        5,
        4,
    )
    .legendary()
    // Rules 614.1a / 122.6.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::PutIntoGraveyard {
            what: ObjectFilter::creature().token(false),
        },
        instead: Instead::ExileWithCounters(vec![(named("blood"), 1)]),
    }))
    // Rules 613.1f / 702.11d: each such ability of those cards, "hexproof
    // from [quality]" included, whoever exiled them.
    .with_ability(Ability::Static(StaticAbility::has_keyword_abilities_of(
        bled(),
        &[
            Keyword::Flying,
            Keyword::FirstStrike,
            Keyword::DoubleStrike,
            Keyword::Deathtouch,
            Keyword::Haste,
            Keyword::Hexproof,
            Keyword::Indestructible,
            Keyword::Lifelink,
            Keyword::Menace,
            Keyword::Reach,
            Keyword::Trample,
            Keyword::Vigilance,
        ],
    )))
    .with_ability(Ability::Static(StaticAbility::has_protection_abilities_of(
        bled(),
    )))
}
