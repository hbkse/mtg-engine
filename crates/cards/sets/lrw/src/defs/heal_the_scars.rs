use crate::ids::HEAL_THE_SCARS;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Heal the Scars: Regenerate target creature. You gain life equal to that creature's toughness.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HEAL_THE_SCARS, "Heal the Scars", "{3}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::regenerate(Objects::Target(0)),
            // The creature's toughness as the spell resolves.
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::Toughness,
                },
            },
        ]),
    )
}
