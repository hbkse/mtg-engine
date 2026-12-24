use crate::ids::ELECTROSIPHON;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Electrosiphon: Counter target spell. You get an amount of {E} (energy counters) equal to its mana value.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ELECTROSIPHON, "Electrosiphon", "{U}{U}{R}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            Effect::counter(0),
            // Rule 608.2h: its mana value as it last existed on the stack, X as chosen.
            Effect::energy(
                PlayerRef::Controller,
                Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::ManaValue,
                },
            ),
        ]),
    )
}
