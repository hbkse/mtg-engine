use crate::ids::PRIMAL_DRUID;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Primal Druid: When this creature dies, you may search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PRIMAL_DRUID, "Primal Druid", "{1}{G}", &["Human", "Druid"], 0, 3)
        .with_ability(
            Ability::triggered(
                Trigger::this_dies(),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::search_library(
                        ObjectFilter::basic_land_card_in_library(),
                        1,
                        CardDestination::BattlefieldTapped,
                    )),
                },
            )
            .with_text("When this creature dies, you may search your library for a basic land card, put it onto the battlefield tapped, then shuffle."),
        )
}
