use crate::helpers::*;
use crate::ids::DRUIDS_REPOSITORY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Druids' Repository: Whenever a creature you control attacks, put a charge counter on this enchantment.
// Remove a charge counter from this enchantment: Add one mana of any color.
pub fn card() -> CardDefinition {
    let charge = || CounterKind::Named("charge".into());
    CardDefinition::enchantment(DRUIDS_REPOSITORY, "Druids' Repository", "{1}{G}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::attacks(creatures_you_control()),
                vec![],
                put_counters(Objects::This, charge(), 1),
            )
            .with_text("Whenever a creature you control attacks, put a charge counter on this enchantment."),
        )
        .with_ability(mana_ability(
            vec![Cost::remove_counters_from(ObjectFilter::attached_self(), charge(), 1)],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
        ))
}
