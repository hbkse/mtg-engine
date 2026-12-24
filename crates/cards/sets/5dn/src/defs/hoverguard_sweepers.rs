use crate::ids::HOVERGUARD_SWEEPERS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Hoverguard Sweepers: Flying
// When this creature enters, you may return up to two target creatures to their owners' hands.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HOVERGUARD_SWEEPERS, "Hoverguard Sweepers", "{6}{U}{U}", &["Drone"], 5, 6)
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::triggered(Trigger::this_enters(), vec![TargetSpec::creature().up_to(Amount::Fixed(2))], Effect::Optional { effect: Box::new(Effect::ReturnToHand(Objects::EachTarget)) }).with_text("When this creature enters, you may return up to two target creatures to their owners' hands."))
}
