use crate::ids::BREATHE_YOUR_LAST;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Breathe Your Last: Destroy target creature or planeswalker. You gain 1 life for each of its colors.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BREATHE_YOUR_LAST, "Breathe Your Last", "{1}{B}{B}").spell(
        vec![TargetSpec::creature_or_planeswalker()],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            // Its colors as it last existed on the battlefield (608.2h).
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::ColorCount,
                },
            },
        ]),
    )
}
