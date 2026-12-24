use crate::ids::CONSUMING_ASHES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Consuming Ashes: Exile target creature. If it had mana value 3 or less, surveil 2. (Look at the top two cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(CONSUMING_ASHES, "Consuming Ashes", "{2}{B}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)),
            // Rule 608.2h: its mana value as it last existed.
            Effect::when(
                Condition::Not(Box::new(Condition::AmountAtLeast {
                    amount: Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::ManaValue,
                    },
                    n: 4,
                })),
                Effect::surveil(2),
            ),
        ]),
    )
}
