use crate::helpers::*;
use crate::ids::THE_WORLD_TREE;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::mana::ManaType::Green;
use mtg_engine_core::target::ObjectFilter;

// The World Tree: This land enters tapped.
// {T}: Add {G}.
// As long as you control six or more lands, lands you control have "{T}: Add one mana of any color."
// {W}{W}{U}{U}{B}{B}{R}{R}{G}{G}, {T}, Sacrifice this land: Search your library for any number of God cards, put them onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::land(THE_WORLD_TREE, "The World Tree")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(Green))
        .with_ability(Ability::as_long_as(
            control_at_least(ObjectFilter::permanent().with_type(CardType::Land), 6),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
                ability: Box::new(Ability::tap_for_mana_of_choice(&all_colors())),
            },
        ))
        .with_ability(
            Ability::activated(
                vec![
                    mana("{W}{W}{U}{U}{B}{B}{R}{R}{G}{G}"),
                    Cost::Tap,
                    Cost::SacrificeThis,
                ],
                vec![],
                Effect::search_library(
                    ObjectFilter::card_in_library().subtype("God"),
                    u32::MAX,
                    CardDestination::Battlefield,
                ),
            )
            .with_text("{W}{W}{U}{U}{B}{B}{R}{R}{G}{G}, {T}, Sacrifice this land: Search your library for any number of God cards, put them onto the battlefield, then shuffle."),
        )
}
