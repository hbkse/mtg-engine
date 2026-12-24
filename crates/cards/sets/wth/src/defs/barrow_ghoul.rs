use crate::helpers::*;
use crate::ids::BARROW_GHOUL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Barrow Ghoul: At the beginning of your upkeep, sacrifice this creature unless you exile the top creature card of your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BARROW_GHOUL, "Barrow Ghoul", "{1}{B}", &["Zombie"], 4, 4)
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Perform {
                        effect: Box::new(Effect::exile(Objects::Matching(
                            ObjectFilter::top_creature_card_of_your_graveyard(),
                        ))),
                        payable: Some(one_exists(
                            ObjectFilter::top_creature_card_of_your_graveyard(),
                        )),
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::sacrifice(Objects::Matching(
                        ObjectFilter::attached_self(),
                    )))),
                },
            )
            .with_text("At the beginning of your upkeep, sacrifice this creature unless you exile the top creature card of your graveyard."),
        )
}
