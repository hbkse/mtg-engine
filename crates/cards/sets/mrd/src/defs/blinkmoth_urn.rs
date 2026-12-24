use crate::helpers::*;
use crate::ids::BLINKMOTH_URN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::ManaProduce;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::turn::Step;

// Blinkmoth Urn: At the beginning of each player's first main phase, if this artifact is untapped, that player adds {C} for each artifact they control.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BLINKMOTH_URN, "Blinkmoth Urn", "{5}")
.with_ability(Ability::triggered_if(Trigger::step_begins(Step::PrecombatMain, Who::Any), this_is_untapped(), vec![], Effect::ForEachPlayer { players: PlayerRef::Triggering, effect: Box::new(Effect::produce(ManaProduce::Per { mana: ManaType::Colorless, filter: artifact().controlled_by_that_player() })) }).with_text("At the beginning of each player's first main phase, if this artifact is untapped, that player adds {C} for each artifact they control."))
}
