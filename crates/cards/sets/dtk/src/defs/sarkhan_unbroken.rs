use crate::helpers::*;
use crate::ids::SARKHAN_UNBROKEN;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sarkhan Unbroken: +1: Draw a card, then add one mana of any color.
// −2: Create a 4/4 red Dragon creature token with flying.
// −8: Search your library for any number of Dragon creature cards, put them onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(SARKHAN_UNBROKEN, "Sarkhan Unbroken", "{2}{G}{U}{R}", "Sarkhan", 4)
        .legendary()
        .with_ability(
            Ability::loyalty(
                1,
                vec![],
                Effect::seq(vec![
                    Effect::draw(1),
                    Effect::produce(ManaProduce::Choice { options: all_colors().to_vec(), count: 1 }),
                ]),
            )
            .with_text("+1: Draw a card, then add one mana of any color."),
        )
        .with_ability(
            Ability::loyalty(-2, vec![], Effect::create_tokens(token("dtk", token_ids::DRAGON_4_4_RED_FLYING), 1))
                .with_text("−2: Create a 4/4 red Dragon creature token with flying."),
        )
        .with_ability(
            Ability::loyalty(
                -8,
                vec![],
                Effect::search_library(
                    ObjectFilter::card_in_library().with_type(CardType::Creature).subtype("Dragon"),
                    99,
                    CardDestination::Battlefield,
                ),
            )
            .with_text("−8: Search your library for any number of Dragon creature cards, put them onto the battlefield, then shuffle."),
        )
}
