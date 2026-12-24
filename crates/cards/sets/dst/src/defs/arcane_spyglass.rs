use crate::helpers::*;
use crate::ids::ARCANE_SPYGLASS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;

// Arcane Spyglass: {2}, {T}, Sacrifice a land: Draw a card and put a charge counter on this artifact.
// Remove three charge counters from this artifact: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ARCANE_SPYGLASS, "Arcane Spyglass", "{4}")
.with_ability(Ability::activated(vec![mana("{2}"), Cost::Tap, Cost::SacrificeMatching(land().you_control())], vec![], Effect::seq(vec![Effect::draw(1), put_counters(Objects::This, named("charge"), 1)])).with_text("{2}, {T}, Sacrifice a land: Draw a card and put a charge counter on this artifact."))
.with_ability(Ability::activated(vec![Cost::RemoveCounters {
                    counter: named("charge"),
                    count: 3,
                }], vec![], Effect::draw(1)).with_text("Remove three charge counters from this artifact: Draw a card."))
}
