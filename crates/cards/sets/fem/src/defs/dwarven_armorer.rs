use crate::helpers::*;
use crate::ids::DWARVEN_ARMORER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Dwarven Armorer: {R}, {T}, Discard a card: Put a +0/+1 counter or a +1/+0 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DWARVEN_ARMORER, "Dwarven Armorer", "{R}", &["Dwarf"], 0, 2)
        .with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::Tap, Cost::DiscardCard],
            vec![TargetSpec::creature()],
            Effect::ChoiceOf(vec![
                put_counters(Objects::Target(0), CounterKind::power_toughness(0, 1), 1),
                put_counters(Objects::Target(0), CounterKind::power_toughness(1, 0), 1),
            ]),
        )
        .with_text(
            "{R}, {T}, Discard a card: Put a +0/+1 counter or a +1/+0 counter on target creature.",
        ),
    )
}
