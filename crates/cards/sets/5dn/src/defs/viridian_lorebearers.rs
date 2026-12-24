use crate::helpers::*;
use crate::ids::VIRIDIAN_LOREBEARERS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Viridian Lorebearers: {3}{G}, {T}: Target creature gets +X/+X until end of turn, where X is the number of artifacts your opponents control.
pub fn card() -> CardDefinition {
    let theirs = || count(artifact().opponent_controls());
    CardDefinition::creature(VIRIDIAN_LOREBEARERS, "Viridian Lorebearers", "{3}{G}", &["Elf", "Shaman"], 3, 3)
.with_ability(Ability::activated(vec![mana("{3}{G}"), Cost::Tap], vec![TargetSpec::creature()], Effect::Pump { what: Objects::Target(0), power: theirs(), toughness: theirs() }).with_text("{3}{G}, {T}: Target creature gets +X/+X until end of turn, where X is the number of artifacts your opponents control."))
}
