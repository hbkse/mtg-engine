use crate::helpers::*;
use crate::ids::RAMPART_ARCHITECT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Rampart Architect: Whenever this creature enters or attacks, create a 1/3 white Wall creature token with defender.
// Whenever a creature you control with defender dies, you may search your library for a basic land card, put that card onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RAMPART_ARCHITECT, "Rampart Architect", "{3}{G}", &["Elephant", "Advisor"], 3, 4)
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
                vec![],
                Effect::create_tokens(token("tdc", token_ids::WALL_1_3_WHITE), 1),
            )
            .with_text("Whenever this creature enters or attacks, create a 1/3 white Wall creature token with defender."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::dies(creatures_you_control().with_keyword(Keyword::Defender)),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::search_library(
                        ObjectFilter::basic_land_card_in_library(),
                        1,
                        CardDestination::BattlefieldTapped,
                    )),
                },
            )
            .with_text("Whenever a creature you control with defender dies, you may search your library for a basic land card, put that card onto the battlefield tapped, then shuffle."),
        )
}
