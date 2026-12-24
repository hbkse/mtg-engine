use crate::helpers::*;
use crate::ids::SEIZAN_PERVERTER_OF_TRUTH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::turn::Step;

// Seizan, Perverter of Truth: At the beginning of each player's upkeep, that player loses 2 life and draws two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SEIZAN_PERVERTER_OF_TRUTH, "Seizan, Perverter of Truth", "{3}{B}{B}", &["Demon", "Spirit"], 6, 5)
.legendary()
.with_ability(Ability::triggered(Trigger::step_begins(Step::Upkeep, Who::Any), vec![], Effect::seq(vec![lose(2, PlayerRef::Triggering), Effect::DrawCards { player: PlayerRef::Triggering, count: Amount::Fixed(2) }])).with_text("At the beginning of each player's upkeep, that player loses 2 life and draws two cards."))
}
