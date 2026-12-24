use crate::helpers::ice_age::then_draw_next_upkeep;
use crate::ids::HEADSTONE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Headstone: Exile target card from a graveyard.
// Draw a card at the beginning of the next turn's upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HEADSTONE, "Headstone", "{1}{B}").spell(
        vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
        then_draw_next_upkeep(Effect::exile(Objects::Target(0))),
    )
}
