use crate::ids::FALKENRATH_GORGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::*;

// Falkenrath Gorger: Each Vampire creature card you own that isn't on the battlefield has madness. The madness cost is equal to its mana cost. (If you discard a card with madness, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
pub fn card() -> CardDefinition {
    // Rules 702.35a / 613.1f: one static per place the cards can be. Madness
    // works as a card is discarded, but "if it has madness" may ask about it
    // anywhere.
    let have_madness = |cards: ObjectFilter| {
        Ability::Static(StaticAbility::GrantAbility {
            filter: cards
                .with_type(CardType::Creature)
                .subtype("Vampire")
                .you_own(),
            ability: Box::new(Ability::madness_equal_to_mana_cost()),
        })
    };
    CardDefinition::creature(
        FALKENRATH_GORGER,
        "Falkenrath Gorger",
        "{R}",
        &["Vampire", "Berserker"],
        2,
        1,
    )
    .with_ability(have_madness(ObjectFilter::card_in_hand()))
    .with_ability(have_madness(ObjectFilter::card_in_exile()))
    .with_ability(have_madness(ObjectFilter::card_in_graveyard()))
    .with_ability(have_madness(ObjectFilter::card_in_library()))
    // Rule 108.2: a spell cast from a card you own is that card.
    .with_ability(have_madness(ObjectFilter::spell().represented_by_card()))
}
