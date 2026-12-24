use crate::ids::WAR_EFFORT;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::ObjectFilter;

// War Effort: Creatures you control get +1/+0.
// Whenever you attack, create a 1/1 red Warrior creature token that's tapped and attacking. Sacrifice it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(WAR_EFFORT, "War Effort", "{3}{R}")
        .with_ability(Ability::anthem(ObjectFilter::creature().you_control(), 1, 0))
        .with_ability(
            Ability::triggered(Trigger::attack(Who::You, 1), vec![], Effect::mobilize(Amount::Fixed(1)))
                .with_text("Whenever you attack, create a 1/1 red Warrior creature token that's tapped and attacking. Sacrifice it at the beginning of the next end step."),
        )
}
