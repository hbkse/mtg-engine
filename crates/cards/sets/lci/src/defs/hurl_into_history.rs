use crate::ids::HURL_INTO_HISTORY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hurl into History: Counter target artifact or creature spell. Discover X, where X is that spell's mana value. (Exile cards from the top of your library until you exile a nonland card with that mana value or less. Cast it without paying its mana cost or put it into your hand. Put the rest on the bottom in a random order.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(HURL_INTO_HISTORY, "Hurl into History", "{3}{U}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::spell().any_type(&[CardType::Artifact, CardType::Creature]),
        )],
        Effect::seq(vec![
            Effect::counter(0),
            // Rule 608.2h: X is the spell's mana value as it last existed.
            Effect::discover(
                PlayerRef::Controller,
                Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::ManaValue,
                },
            ),
        ]),
    )
}
