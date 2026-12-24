use crate::helpers::*;
use crate::ids::GLOIN_DWARF_EMISSARY;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Glóin, Dwarf Emissary: Whenever you cast a historic spell, create a Treasure token. This ability triggers only once each turn. (Artifacts, legendaries, and Sagas are historic.)
// {T}, Sacrifice a Treasure: Goad target creature. (Until your next turn, that creature attacks each combat if able and attacks a player other than you if able.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(GLOIN_DWARF_EMISSARY, "Glóin, Dwarf Emissary", "{2}{R}", &["Dwarf", "Advisor"], 3, 3).legendary()
.with_ability(Ability::triggered_once_per_turn(historic_spell_cast(), vec![], Effect::create_tokens(token("ltr", token_ids::TREASURE), 1)).with_text("Whenever you cast a historic spell, create a Treasure token. This ability triggers only once each turn. (Artifacts, legendaries, and Sagas are historic.)"))
.with_ability(Ability::activated(vec![Cost::Tap, Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Treasure").you_control())], vec![TargetSpec::creature()], Effect::goad(Objects::Target(0))).with_text("{T}, Sacrifice a Treasure: Goad target creature. (Until your next turn, that creature attacks each combat if able and attacks a player other than you if able.)"))
}
