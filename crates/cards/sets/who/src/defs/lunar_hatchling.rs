use crate::ids::LUNAR_HATCHLING;
use mtg_engine_core::ability::{Ability, Cost, Keyword, KeywordCost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

// Lunar Hatchling: Flying, trample
// Basic landcycling {2} ({2}, Discard this card: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.)
// Escape—{4}{G}{U}, Exile a land you control, Exile five other cards from your graveyard. (You may cast this card from your graveyard for its escape cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LUNAR_HATCHLING,
        "Lunar Hatchling",
        "{4}{G}{U}",
        &["Alien", "Beast"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Trample])
    .with_ability(Ability::typecycling("Basic land", "{2}"))
    .with_ability(Ability::Escape {
        cost: KeywordCost::Mana(ManaCost::parse("{4}{G}{U}").unwrap()),
        additional: vec![
            Cost::ExileMatching(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
            ),
            Cost::exile_cards(ObjectFilter::card_in_graveyard().you_own().other(), 5),
        ],
    })
}
