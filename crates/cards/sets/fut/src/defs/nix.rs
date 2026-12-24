use crate::ids::NIX;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Nix: Counter target spell if no mana was spent to cast it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(NIX, "Nix", "{U}").spell(
        vec![TargetSpec::spell()],
        Effect::when(
            Condition::AmountEquals {
                amount: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::ManaSpentToCast,
                },
                n: 0,
            },
            Effect::counter(0),
        ),
    )
}
