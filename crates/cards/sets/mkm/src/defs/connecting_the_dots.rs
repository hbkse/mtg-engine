use crate::helpers::*;
use crate::ids::CONNECTING_THE_DOTS;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};

// Connecting the Dots: Whenever a creature you control attacks, exile the top card of your library face down. (You can't look at it.)
// {1}{R}, Discard your hand, Sacrifice this enchantment: Put all cards exiled with this enchantment into their owners' hands.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CONNECTING_THE_DOTS, "Connecting the Dots", "{1}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::attacks(creatures_you_control()),
                vec![],
                // Rules 406.3, 607.2a: face down, "with" this enchantment.
                Effect::ExileFaceDownWithSource(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(1)),
                }),
            )
            .with_text("Whenever a creature you control attacks, exile the top card of your library face down."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}{R}"), Cost::DiscardHand, Cost::SacrificeThis],
                vec![],
                Effect::ReturnToHand(Objects::ExiledWithThis),
            )
            .with_text("{1}{R}, Discard your hand, Sacrifice this enchantment: Put all cards exiled with this enchantment into their owners' hands."),
        )
}
