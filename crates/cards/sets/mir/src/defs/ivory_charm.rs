use crate::helpers::*;
use crate::ids::IVORY_CHARM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ivory Charm: Choose one —
// • All creatures get -2/-0 until end of turn.
// • Tap target creature.
// • Prevent the next 1 damage that would be dealt to any target this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(IVORY_CHARM, "Ivory Charm", "{W}").modal(vec![
        (
            vec![],
            pump_all(ObjectFilter::creature(), Amount::Fixed(-2)),
        ),
        (
            vec![TargetSpec::creature()],
            Effect::Tap(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::any_target()],
            Effect::prevent_next_damage_to_target(0, Amount::Fixed(1)),
        ),
    ])
}
