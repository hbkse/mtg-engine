use crate::ids::ATRAXA_GRAND_UNIFIER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, Together};

// Atraxa, Grand Unifier: Flying, vigilance, deathtouch, lifelink
// When Atraxa enters, reveal the top ten cards of your library. For each card type, you may put a card of that type from among the revealed cards into your hand. Put the rest on the bottom of your library in a random order. (Artifact, battle, creature, enchantment, instant, land, planeswalker, and sorcery are card types.)
pub fn card() -> CardDefinition {
    // Every card type a card in a library can have (rule 205.2a): kindred
    // too, though the reminder text's list leaves it out.
    let types = [
        CardType::Artifact,
        CardType::Battle,
        CardType::Creature,
        CardType::Enchantment,
        CardType::Instant,
        CardType::Kindred,
        CardType::Land,
        CardType::Planeswalker,
        CardType::Sorcery,
    ];
    CardDefinition::creature(
        ATRAXA_GRAND_UNIFIER,
        "Atraxa, Grand Unifier",
        "{3}{G}{W}{U}{B}",
        &["Phyrexian", "Angel"],
        7,
        7,
    )
    .legendary()
    .with_keywords(&[
        Keyword::Flying,
        Keyword::Vigilance,
        Keyword::Deathtouch,
        Keyword::Lifelink,
    ])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::Reveal(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::Fixed(10)),
            }),
            // One card for each type: each chosen card fills a different
            // type's description.
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(10),
                filter: ObjectFilter::card_in_library(),
                min: 0,
                max: types.len() as u32,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![Together::EachMatchesADifferent(
                    types
                        .iter()
                        .map(|t| ObjectFilter::card_in_library().with_type(*t))
                        .collect(),
                )],
            },
        ]))
        .with_text("When Atraxa enters, reveal the top ten cards of your library. For each card type, you may put a card of that type from among the revealed cards into your hand. Put the rest on the bottom of your library in a random order."),
    )
}
