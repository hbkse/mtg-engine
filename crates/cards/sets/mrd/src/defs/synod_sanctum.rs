use crate::helpers::*;
use crate::ids::SYNOD_SANCTUM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Synod Sanctum: {2}, {T}: Exile target permanent you control.
// {2}, Sacrifice this artifact: Return all cards exiled with this artifact to the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SYNOD_SANCTUM, "Synod Sanctum", "{1}")
.with_ability(Ability::activated(vec![mana("{2}"), Cost::Tap], vec![TargetSpec::permanent().you_control()], Effect::ExileWithSource(Objects::Target(0))).with_text("{2}, {T}: Exile target permanent you control."))
.with_ability(Ability::activated(vec![mana("{2}"), Cost::SacrificeThis], vec![], Effect::PutOntoBattlefield { what: Objects::ExiledWithThis, owner_controls: false, under: None, attached_to: None, tapped: false, counters: vec![] }).with_text("{2}, Sacrifice this artifact: Return all cards exiled with this artifact to the battlefield under your control."))
}
