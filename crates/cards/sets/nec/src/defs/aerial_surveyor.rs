use crate::helpers::*;
use crate::ids::AERIAL_SURVEYOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Condition, Effect};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Aerial Surveyor: Flying
// Whenever this Vehicle attacks, if defending player controls more lands than you, search your library for a basic Plains card, put it onto the battlefield tapped, then shuffle.
// Crew 2
pub fn card() -> CardDefinition {
    let lands = || ObjectFilter::permanent().with_type(CardType::Land);
    CardDefinition::artifact(AERIAL_SURVEYOR,
        "Aerial Surveyor", "{2}{W}")
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 4)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered_if(
                Trigger::this_attacks(),
                Condition::AmountAtLeast {
                    amount: Amount::Minus(
                        Box::new(count(
                            lands().controlled_by(ControllerFilter::DefendingPlayer),
                        )),
                        Box::new(count(lands().you_control())),
                    ),
                    n: 1,
                },
                vec![],
                Effect::search_library(
                    ObjectFilter::basic_land_card_in_library().subtype("Plains"),
                    1,
                    CardDestination::BattlefieldTapped,
                ),
            )
            .with_text("Whenever this Vehicle attacks, if defending player controls more lands than you, search your library for a basic Plains card, put it onto the battlefield tapped, then shuffle."),
        )
        .with_ability(Ability::crew(2))
}
