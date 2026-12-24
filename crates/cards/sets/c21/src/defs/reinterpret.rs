use crate::ids::REINTERPRET;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
// Reinterpret: Counter target spell. You may cast a spell with equal or lesser mana value from your hand without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REINTERPRET, "Reinterpret", "{2}{U}{R}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            Effect::counter(0),
            // Rule 608.2h: the spell's mana value as it last existed, the X it
            // was cast with included; judged on the spell as it's cast.
            Effect::may_cast(
                Objects::Matching(ObjectFilter::card_in_hand().you_own()),
                true,
            )
            .cast_mana_value_at_most(Amount::Quantity {
                of: Objects::Target(0),
                what: Quantity::ManaValue,
            }),
        ]),
    )
}
