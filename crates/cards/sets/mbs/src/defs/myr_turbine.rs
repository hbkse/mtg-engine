use crate::helpers::*;
use crate::ids::MYR_TURBINE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Myr Turbine: {T}: Create a 1/1 colorless Myr artifact creature token.
// {T}, Tap five untapped Myr you control: Search your library for a Myr creature card, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MYR_TURBINE, "Myr Turbine", "{5}")
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                Effect::create_tokens(token("mbs", token_ids::MYR_1_1_COLORLESS), 1),
            )
            .with_text("{T}: Create a 1/1 colorless Myr artifact creature token."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    Cost::Tap,
                    Cost::tap_matching(
                        ObjectFilter::permanent()
                            .subtype("Myr")
                            .you_control()
                            .tapped(false),
                        5,
                    ),
                ],
                vec![],
                Effect::search_library(
                    ObjectFilter::card_in_library()
                        .with_type(CardType::Creature)
                        .subtype("Myr"),
                    1,
                    CardDestination::Battlefield,
                ),
            )
            .with_text("{T}, Tap five untapped Myr you control: Search your library for a Myr creature card, put it onto the battlefield, then shuffle."),
        )
}
