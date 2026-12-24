use crate::helpers::*;
use crate::ids::NOXIOUS_ASSAULT;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, That};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Noxious Assault: Creatures you control get +2/+2 until end of turn. Whenever a creature blocks this turn, its controller gets a poison counter.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(NOXIOUS_ASSAULT, "Noxious Assault", "{3}{G}{G}").spell(
        vec![],
        Effect::seq(vec![
            pump_team(2, 2),
            Effect::delayed(
                DelayedAt::WheneverThisTurn(Box::new(Trigger::Blocks {
                    what: ObjectFilter::creature(),
                    each_creature: false,
                    blocked: None,
                })),
                Effect::poison_counters(PlayerRef::ControllerOf(That::Triggering), 1),
            ),
        ]),
    )
}
