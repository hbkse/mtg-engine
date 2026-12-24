use crate::helpers::*;
use crate::ids::THE_PROMISE_OF_KAHLESS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// The Promise of Kahless: You may sacrifice a Klingon or Warrior. If you do, return all other Klingon and Warrior creature cards from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(THE_PROMISE_OF_KAHLESS, "The Promise of Kahless", "{4}{B}").spell(
        vec![],
        Effect::PayOrElse {
            payer: PlayerRef::Controller,
            // Any permanent of either type, not only a creature.
            cost: ResolutionCost::Sacrifice {
                filter: ObjectFilter::permanent()
                    .subtype("Klingon")
                    .subtype("Warrior")
                    .you_control(),
            },
            // "Other": not the card just sacrificed.
            then: Some(Box::new(Effect::put_onto_battlefield(Objects::Matching(
                creature_card_in_your_graveyard()
                    .subtype("Klingon")
                    .subtype("Warrior")
                    .other_than(Objects::named("paid")),
            )))),
            otherwise: None,
        },
    )
}
