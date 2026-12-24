use crate::helpers::*;
use crate::ids::EXTRAVAGANT_SPIRIT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Extravagant Spirit: Flying
// At the beginning of your upkeep, sacrifice this creature unless you pay {1} for each card in your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EXTRAVAGANT_SPIRIT, "Extravagant Spirit", "{3}{U}", &["Spirit"], 4, 4)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                // Rule 118.12: the cost is computed as it resolves (608.2h).
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::ManaAmount {
                        amount: count(ObjectFilter::card_in_hand().you_own()),
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
                },
            )
            .with_text("At the beginning of your upkeep, sacrifice this creature unless you pay {1} for each card in your hand."),
        )
}
