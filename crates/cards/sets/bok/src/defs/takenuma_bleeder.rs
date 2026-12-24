use crate::helpers::*;
use crate::ids::TAKENUMA_BLEEDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Takenuma Bleeder: Whenever this creature attacks or blocks, you lose 1 life if you don't control a Demon.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TAKENUMA_BLEEDER, "Takenuma Bleeder", "{2}{B}", &["Ogre", "Shaman"], 3, 3)
.with_ability(Ability::triggered(Trigger::AnyOf(vec![Trigger::this_attacks(), Trigger::Blocks { what: ObjectFilter::attached_self(), each_creature: false, blocked: None }]), vec![], Effect::when(you_control_no("Demon"), lose(1, PlayerRef::Controller))).with_text("Whenever this creature attacks or blocks, you lose 1 life if you don't control a Demon."))
}
