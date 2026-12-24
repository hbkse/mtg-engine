use crate::helpers::*;
use crate::ids::ASHEN_SKIN_ZUBERA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Ashen-Skin Zubera: When this creature dies, target opponent discards a card for each Zubera that died this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ASHEN_SKIN_ZUBERA, "Ashen-Skin Zubera", "{1}{B}", &["Zubera", "Spirit"], 1, 2)
.with_ability(Ability::triggered(Trigger::this_dies(), vec![TargetSpec::opponent()], Effect::Discard { player: PlayerRef::Target(0), count: Some(zubera_died()) }).with_text("When this creature dies, target opponent discards a card for each Zubera that died this turn."))
}
