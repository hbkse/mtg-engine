use crate::helpers::*;
use crate::ids::UNSPEAKABLE_SYMBOL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Unspeakable Symbol: Pay 3 life: Put a +1/+1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(UNSPEAKABLE_SYMBOL, "Unspeakable Symbol", "{1}{B}{B}").with_ability(
        Ability::activated(
            vec![Cost::PayLife(3)],
            vec![TargetSpec::creature()],
            plus_one_counter(Objects::Target(0)),
        )
        .with_text("Pay 3 life: Put a +1/+1 counter on target creature."),
    )
}
