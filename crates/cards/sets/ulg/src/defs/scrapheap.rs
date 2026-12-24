use crate::helpers::*;
use crate::ids::SCRAPHEAP;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::FilterZone;

// Scrapheap: Whenever an artifact or enchantment is put into your graveyard from the battlefield, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SCRAPHEAP, "Scrapheap", "{3}")
.with_ability(Ability::triggered(Trigger::put_into_graveyard_from(artifact_or_enchantment().you_own(), FilterZone::Battlefield), vec![], Effect::gain_life(1)).with_text("Whenever an artifact or enchantment is put into your graveyard from the battlefield, you gain 1 life."))
}
