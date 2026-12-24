use crate::ids::VIRIDIAN_HARVEST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Viridian Harvest: Enchant artifact
// When enchanted artifact is put into a graveyard, you gain 6 life.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        VIRIDIAN_HARVEST,
        "Viridian Harvest",
        "{G}",
        ObjectFilter::permanent().with_type(CardType::Artifact),
    )
    .with_ability(
        // Rule 603.10a: judged as the artifact was on the battlefield.
        Ability::triggered(
            Trigger::put_into_graveyard_from(ObjectFilter::attached(), FilterZone::Battlefield),
            vec![],
            Effect::gain_life(6),
        )
        .with_text("When enchanted artifact is put into a graveyard, you gain 6 life."),
    )
}
