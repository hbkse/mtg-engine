use crate::helpers::*;
use crate::ids::LIGHTNING_COILS;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;

// Lightning Coils: Whenever a nontoken creature you control dies, put a charge counter on this artifact.
// At the beginning of your upkeep, if this artifact has five or more charge counters on it, remove all of them from it and create that many 3/1 red Elemental creature tokens with haste. Exile them at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(LIGHTNING_COILS, "Lightning Coils", "{3}")
.with_ability(Ability::triggered(Trigger::dies(creatures_you_control().token(false)), vec![], put_counters(Objects::This, named("charge"), 1)).with_text("Whenever a nontoken creature you control dies, put a charge counter on this artifact."))
.with_ability(Ability::triggered_if(Trigger::your_upkeep(), Condition::AmountAtLeast { amount: charge_counters(), n: 5 }, vec![], Effect::seq(vec![
    Effect::RemoveCounters { from: Objects::This, counter: named("charge"), count: charge_counters() }.named("removed"),
    Effect::create_tokens_for(PlayerRef::Controller, token("mrd", token_ids::ELEMENTAL_3_1_RED_HASTE), Amount::named("removed")).named("made"),
    at_next_end_step(Effect::exile(Objects::named("made"))),
])).with_text("At the beginning of your upkeep, if this artifact has five or more charge counters on it, remove all of them from it and create that many 3/1 red Elemental creature tokens with haste. Exile them at the beginning of the next end step."))
}
