use crate::helpers::*;
use crate::ids::GEMSTONE_ARRAY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::ManaProduce;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Gemstone Array: {2}: Put a charge counter on this artifact.
// Remove a charge counter from this artifact: Add one mana of any color.
pub fn card() -> CardDefinition {
    let charge = || CounterKind::Named("charge".into());
    CardDefinition::artifact(GEMSTONE_ARRAY, "Gemstone Array", "{4}")
        .with_ability(
            Ability::activated(
                vec![mana("{2}")],
                vec![],
                put_counters(Objects::This, named("charge"), 1),
            )
            .with_text("{2}: Put a charge counter on this artifact."),
        )
        .with_ability(mana_ability(
            vec![Cost::remove_counters_from(
                ObjectFilter::attached_self(),
                charge(),
                1,
            )],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
        ))
}
