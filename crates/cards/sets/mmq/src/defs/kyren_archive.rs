use crate::helpers::*;
use crate::ids::KYREN_ARCHIVE;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};

// Kyren Archive: At the beginning of your upkeep, you may exile the top card of your library face down.
// {5}, Discard your hand, Sacrifice this artifact: Put all cards exiled with this artifact into their owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(KYREN_ARCHIVE, "Kyren Archive", "{3}")
        .with_subtypes(&["Book"])
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::ExileFaceDownWithSource(Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(Amount::Fixed(1)),
                    })),
                },
            )
            .with_text("At the beginning of your upkeep, you may exile the top card of your library face down."),
        )
        // Rule 607.2a: linked to the ability above.
        .with_ability(
            Ability::activated(
                vec![mana("{5}"), Cost::DiscardHand, Cost::SacrificeThis],
                vec![],
                Effect::ReturnToHand(Objects::ExiledWithThis),
            )
            .with_text("{5}, Discard your hand, Sacrifice this artifact: Put all cards exiled with this artifact into their owner's hand."),
        )
}
