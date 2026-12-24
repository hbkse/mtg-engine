use crate::helpers::*;
use crate::ids::SHIREI_SHIZOS_CARETAKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Shirei, Shizo's Caretaker: Whenever a creature with power 1 or less is put into your graveyard from the battlefield, you may return that card to the battlefield at the beginning of the next end step if Shirei is still on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHIREI_SHIZOS_CARETAKER, "Shirei, Shizo's Caretaker", "{4}{B}", &["Spirit"], 2, 2)
.legendary()
.with_ability(Ability::triggered(Trigger::dies(ObjectFilter::creature().max_power(1).you_own()), vec![],
    // The choice is made at the end step.
    at_next_end_step(Effect::when(Condition::this_on_battlefield(), Effect::Optional { effect: Box::new(Effect::put_onto_battlefield(Objects::Triggering)) }))).with_text("Whenever a creature with power 1 or less is put into your graveyard from the battlefield, you may return that card to the battlefield at the beginning of the next end step if Shirei is still on the battlefield."))
}
