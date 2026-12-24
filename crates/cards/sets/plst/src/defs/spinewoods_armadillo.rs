use crate::helpers::*;
use crate::ids::SPINEWOODS_ARMADILLO;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Reach};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Spinewoods Armadillo: Reach
// Ward {3} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {3}.)
// {1}{G}, Discard this card: Search your library for a basic land card or a Desert card, reveal it, put it into your hand, then shuffle. You gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPINEWOODS_ARMADILLO,
        "Spinewoods Armadillo",
        "{4}{G}{G}",
        &["Armadillo"],
        7,
        7,
    )
    .with_keywords(&[Reach])
    .with_ability(Ability::ward("{3}", 0))
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}"), Cost::DiscardThis],
            vec![],
            Effect::seq(vec![
                Effect::search_library(
                    ObjectFilter::card_in_library().any_of(vec![
                        ObjectFilter::basic_land_card_in_library(),
                        ObjectFilter::card_in_library()
                            .with_type(CardType::Land)
                            .subtype("Desert"),
                    ]),
                    1,
                    CardDestination::Hand,
                ),
                Effect::gain_life(3),
            ]),
        )
        .with_text("{1}{G}, Discard this card: Search your library for a basic land card or a Desert card, reveal it, put it into your hand, then shuffle. You gain 3 life."),
    )
}
