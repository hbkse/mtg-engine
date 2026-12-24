use crate::helpers::*;
use crate::ids::MYOJIN_OF_SEEING_WINDS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Myojin of Seeing Winds: Myojin of Seeing Winds enters with a divinity counter on it if you cast it from your hand.
// Myojin of Seeing Winds has indestructible as long as it has a divinity counter on it.
// Remove a divinity counter from Myojin of Seeing Winds: Draw a card for each permanent you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MYOJIN_OF_SEEING_WINDS, "Myojin of Seeing Winds", "{7}{U}{U}{U}", &["Spirit"], 3, 3)
.legendary()
.with_ability(divinity_counter())
.with_ability(divinity_indestructible())
.with_ability(Ability::activated(vec![Cost::RemoveCounters { counter: named("divinity"), count: 1 }], vec![], Effect::DrawCards { player: PlayerRef::Controller, count: count(ObjectFilter::permanent().you_control()) }).with_text("Remove a divinity counter from Myojin of Seeing Winds: Draw a card for each permanent you control."))
}
