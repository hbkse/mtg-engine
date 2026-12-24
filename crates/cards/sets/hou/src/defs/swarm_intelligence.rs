use crate::helpers::*;
use crate::ids::SWARM_INTELLIGENCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Swarm Intelligence: Whenever you cast an instant or sorcery spell, you may copy that spell. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SWARM_INTELLIGENCE, "Swarm Intelligence", "{6}{U}").with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, instant_or_sorcery_spell()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::copy_spell(Objects::Triggering)),
            },
        )
        .with_text("Whenever you cast an instant or sorcery spell, you may copy that spell. You may choose new targets for the copy."),
    )
}
