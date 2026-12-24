use crate::ids::DEFENDER_EN_VEC;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Defender en-Vec: Fading 4 (This creature enters with four fade counters on it. At the beginning of your upkeep, remove a fade counter from it. If you can't, sacrifice it.)
// Remove a fade counter from this creature: Prevent the next 2 damage that would be dealt to any target this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DEFENDER_EN_VEC, "Defender en-Vec", "{3}{W}", &["Human", "Cleric"], 2, 4)
        .fading(4)
        .with_ability(
            Ability::activated(
                vec![Cost::RemoveCounters {
                    counter: CounterKind::fade(),
                    count: 1,
                }],
                vec![TargetSpec::any_target()],
                Effect::prevent_next_damage_to_target(0, Amount::Fixed(2)),
            )
            .with_text("Remove a fade counter from this creature: Prevent the next 2 damage that would be dealt to any target this turn."),
        )
}
