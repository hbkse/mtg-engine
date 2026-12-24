use crate::helpers::*;
use crate::ids::BIBLIOPLEX_KRAKEN;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};

// Biblioplex Kraken: When this creature enters, scry 3. (Look at the top three cards of your library, then put any number of them on the bottom and the rest on top in any order.)
// Whenever this creature attacks, you may return another creature you control to its owner's hand. If you do, this creature can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BIBLIOPLEX_KRAKEN, "Biblioplex Kraken", "{4}{U}", &["Kraken"], 4, 5)
        .with_ability(Ability::when_enters(Effect::Scry(Amount::Fixed(3))).with_text("When this creature enters, scry 3."))
        .with_ability(Ability::when_attacks(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::return_to_hand(creatures_you_control().other()),
            then: Some(Box::new(Effect::restrict(Objects::This, Restriction::CantBeBlocked))),
            otherwise: None,
        }).with_text("Whenever this creature attacks, you may return another creature you control to its owner's hand. If you do, this creature can't be blocked this turn."))
}
