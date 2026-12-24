use crate::ids::RUSHING_TIDE_ZUBERA;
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

// Rushing-Tide Zubera: When this creature dies, if 4 or more damage was dealt to it this turn, draw three cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RUSHING_TIDE_ZUBERA, "Rushing-Tide Zubera", "{2}{U}{U}", &["Zubera", "Spirit"], 3, 3)
.with_ability(Ability::triggered_if(Trigger::this_dies(), Condition::AmountAtLeast { amount: Amount::SumEvents {
    event: EventFilter::new(EventKind::DamageDealt).object(ObjectFilter::attached_self()), window: Window::ThisTurn }, n: 4 }, vec![], Effect::draw(3)).with_text("When this creature dies, if 4 or more damage was dealt to it this turn, draw three cards."))
}
