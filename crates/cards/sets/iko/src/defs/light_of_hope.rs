use crate::helpers::*;
use crate::ids::LIGHT_OF_HOPE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Light of Hope: Choose one —
// • You gain 4 life.
// • Destroy target enchantment.
// • Put a +1/+1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LIGHT_OF_HOPE, "Light of Hope", "{W}").modal(vec![
        (vec![], Effect::gain_life(4)),
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Enchantment),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
        (vec![TargetSpec::creature()], plus_counter(0)),
    ])
}
