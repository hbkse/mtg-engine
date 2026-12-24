use crate::ids::GROFFSKITHUR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Groffskithur: Whenever this creature becomes blocked, you may return target card named Groffskithur from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GROFFSKITHUR, "Groffskithur", "{5}{G}", &["Beast"], 3, 3)
.with_ability(Ability::triggered(Trigger::BecomesBlocked { what: ObjectFilter::attached_self(), each_creature: false, by: None }, vec![TargetSpec::object(ObjectFilter::card_in_graveyard().named("Groffskithur").you_own())], Effect::Optional { effect: Box::new(Effect::ReturnToHand(Objects::Target(0))) }).with_text("Whenever this creature becomes blocked, you may return target card named Groffskithur from your graveyard to your hand."))
}
