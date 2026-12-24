use crate::ids::ROOTLESS_YEW;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Rootless Yew: When this creature dies, search your library for a creature card with power or toughness 6 or greater, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ROOTLESS_YEW, "Rootless Yew", "{3}{G}{G}", &["Treefolk"], 5, 4)
        .with_ability(
            Ability::triggered(
                Trigger::this_dies(),
                vec![],
                Effect::search_library(
                    ObjectFilter::card_in_library()
                        .with_type(CardType::Creature)
                        .any_of(vec![
                            ObjectFilter::card_in_library().min_power(6),
                            ObjectFilter::card_in_library().min_toughness(6),
                        ]),
                    1,
                    CardDestination::Hand,
                ),
            )
            .with_text("When this creature dies, search your library for a creature card with power or toughness 6 or greater, reveal it, put it into your hand, then shuffle."),
        )
}
