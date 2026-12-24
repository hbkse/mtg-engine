use crate::helpers::*;
use crate::ids::MORIOK_SCAVENGER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::Predicate;
use mtg_engine_core::target::TargetSpec;

// Moriok Scavenger: When this creature enters, you may return target artifact creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MORIOK_SCAVENGER, "Moriok Scavenger", "{3}{B}", &["Human", "Rogue"], 2, 3)
.with_ability(Ability::triggered(Trigger::this_enters(), vec![TargetSpec::object(creature_card_in_your_graveyard().with(Predicate::Type(vec![CardType::Artifact])))], Effect::Optional { effect: Box::new(Effect::ReturnToHand(Objects::Target(0))) }).with_text("When this creature enters, you may return target artifact creature card from your graveyard to your hand."))
}
