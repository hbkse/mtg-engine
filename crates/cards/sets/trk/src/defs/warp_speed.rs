use crate::helpers::*;
use crate::ids::WARP_SPEED;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, CardDestination, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Warp Speed: Lands you control enter untapped.
// When this enchantment enters, search your library for a basic land card or Planet card, reveal it, put it into your hand, then shuffle.
// Strange new worlds — {7}{U}{U}, Sacrifice this enchantment: Draw two cards. This ability costs {X} less to activate, where X is the number of differently named lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(WARP_SPEED, "Warp Speed", "{2}{G}")
        .with_ability(Ability::Static(StaticAbility::EntersUntapped {
            filter: ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        }))
        .with_ability(
            Ability::when_enters(Effect::search_library(
                ObjectFilter::card_in_library().any_of(vec![
                    ObjectFilter::basic_land_card_in_library(),
                    ObjectFilter::card_in_library().subtype("Planet"),
                ]),
                1,
                CardDestination::Hand,
            ))
            .with_text("When this enchantment enters, search your library for a basic land card or Planet card, reveal it, put it into your hand, then shuffle."),
        )
        .with_ability(
            Ability::Activated(ActivatedAbility {
                costs_less: Some(Amount::Aggregate {
                    over: Objects::Matching(
                        ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .you_control(),
                    ),
                    what: Aggregate::DistinctNames,
                }),
                ..ActivatedAbility::new(
                    vec![mana("{7}{U}{U}"), Cost::SacrificeThis],
                    vec![],
                    Effect::draw(2),
                )
            })
            .with_text("Strange new worlds — {7}{U}{U}, Sacrifice this enchantment: Draw two cards. This ability costs {X} less to activate, where X is the number of differently named lands you control."),
        )
}
