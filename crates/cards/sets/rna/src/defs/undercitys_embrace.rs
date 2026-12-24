use crate::helpers::*;
use crate::ids::UNDERCITYS_EMBRACE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Undercity's Embrace: Target opponent sacrifices a creature of their choice. If you control a creature with power 4 or greater, you gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(UNDERCITYS_EMBRACE, "Undercity's Embrace", "{2}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::PlayerSacrifices {
                player: PlayerRef::Target(0),
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
            },
            Effect::when(
                control_at_least(creatures_you_control().min_power(4), 1),
                Effect::gain_life(4),
            ),
        ]),
    )
}
