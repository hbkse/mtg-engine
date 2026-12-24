use crate::ids::BURNING_EYE_ZUBERA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::event::EventKind;
use mtg_engine_core::event::Window;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Burning-Eye Zubera: When this creature dies, if 4 or more damage was dealt to it this turn, this creature deals 3 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BURNING_EYE_ZUBERA, "Burning-Eye Zubera", "{2}{R}{R}", &["Zubera", "Spirit"], 3, 3)
.with_ability(Ability::triggered_if(Trigger::this_dies(), Condition::AmountAtLeast { amount: Amount::SumEvents { event: EventFilter::new(EventKind::DamageDealt).object(ObjectFilter::attached_self()), window: Window::ThisTurn }, n: 4 }, vec![TargetSpec::any_target()], Effect::damage(3, 0)).with_text("When this creature dies, if 4 or more damage was dealt to it this turn, this creature deals 3 damage to any target."))
}
