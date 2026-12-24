use crate::helpers::*;
use crate::ids::CONTEST_OF_CLAWS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef, Quantity};
use mtg_engine_core::target::TargetSpec;

// Contest of Claws: Target creature you control deals damage equal to its power to another target creature. If excess damage was dealt this way, discover X, where X is that excess damage. (Exile cards from the top of your library until you exile a nonland card with that mana value or less. Cast it without paying its mana cost or put it into your hand. Put the rest on the bottom in a random order.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CONTEST_OF_CLAWS, "Contest of Claws", "{1}{G}").spell(
        vec![TargetSpec::creature().you_control(), TargetSpec::creature()],
        Effect::seq(vec![
            deals_its(0, 1, Quantity::Power).named("damaged"),
            // Rule 120.4b: the excess damage.
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::excess_named("damaged"),
                    n: 1,
                },
                Effect::discover(PlayerRef::Controller, Amount::excess_named("damaged")),
            ),
        ]),
    )
}
