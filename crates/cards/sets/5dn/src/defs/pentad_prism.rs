use crate::helpers::*;
use crate::ids::PENTAD_PRISM;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::ManaProduce;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Pentad Prism: Sunburst (This artifact enters with a charge counter on it for each color of mana spent to cast it.)
// Remove a charge counter from this artifact: Add one mana of any color.
pub fn card() -> CardDefinition {
    let charge = || CounterKind::Named("charge".into());
    CardDefinition::artifact(PENTAD_PRISM, "Pentad Prism", "{2}")
        .sunburst()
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
