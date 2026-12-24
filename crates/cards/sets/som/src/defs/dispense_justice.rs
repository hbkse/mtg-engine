use crate::helpers::*;
use crate::ids::DISPENSE_JUSTICE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dispense Justice: Target player sacrifices an attacking creature of their choice.
// Metalcraft — That player sacrifices two attacking creatures of their choice instead if you control three or more artifacts.
pub fn card() -> CardDefinition {
    let sacrifice = |n: i32| Effect::PlayerSacrifices {
        player: PlayerRef::Target(0),
        filter: ObjectFilter::creature().attacking(),
        count: Amount::Fixed(n),
    };
    CardDefinition::instant(DISPENSE_JUSTICE, "Dispense Justice", "{2}{W}").spell(
        vec![TargetSpec::player()],
        Effect::if_else(metalcraft(), sacrifice(2), sacrifice(1)),
    )
}
