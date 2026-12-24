use crate::helpers::*;
use crate::ids::RETREAT_TO_KAZANDU;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Retreat to Kazandu: Landfall — Whenever a land you control enters, choose one —
// • Put a +1/+1 counter on target creature.
// • You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RETREAT_TO_KAZANDU, "Retreat to Kazandu", "{2}{G}").with_ability(
        Ability::triggered_modal(
            landfall(),
            None,
            vec![
                (vec![TargetSpec::creature()], plus_counter(0)),
                (vec![], Effect::gain_life(2)),
            ],
            false,
        )
        .with_text("Landfall — Whenever a land you control enters, choose one —\n• Put a +1/+1 counter on target creature.\n• You gain 2 life."),
    )
}
