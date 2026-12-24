use crate::helpers::*;
use crate::ids::THOUSAND_YEAR_STORM;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::event::EventFilter;

// Thousand-Year Storm: Whenever you cast an instant or sorcery spell, copy it for each other instant and sorcery spell you've cast before it this turn. You may choose new targets for the copies.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(THOUSAND_YEAR_STORM, "Thousand-Year Storm", "{4}{U}{R}")
        .with_ability(Ability::triggered(
            Trigger::you_cast(instant_or_sorcery_spell()),
            vec![],
            // Rules 601.2i / 702.40a: only those cast before it, not those
            // cast in response to this trigger.
            Effect::copy_spell(Objects::Triggering).times(Amount::spells_cast_this_turn_before(
                EventFilter::cast(Who::You, instant_or_sorcery_spell()),
                Objects::Triggering,
            )),
        ).with_text("Whenever you cast an instant or sorcery spell, copy it for each other instant and sorcery spell you've cast before it this turn. You may choose new targets for the copies."))
}
