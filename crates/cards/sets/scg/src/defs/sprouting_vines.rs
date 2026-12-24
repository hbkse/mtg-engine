use crate::helpers::*;
use crate::ids::SPROUTING_VINES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Sprouting Vines: Search your library for a basic land card, reveal that card, put it into your hand, then shuffle.
// Storm (When you cast this spell, copy it for each spell cast before it this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SPROUTING_VINES, "Sprouting Vines", "{2}{G}")
        .spell(vec![], search_basic_lands(1, CardDestination::Hand))
        .with_ability(Ability::storm())
}
