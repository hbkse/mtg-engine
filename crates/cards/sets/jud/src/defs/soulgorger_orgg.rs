use crate::ids::SOULGORGER_ORGG;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Soulgorger Orgg: Trample
// When this creature enters, you lose all but 1 life.
// When this creature leaves the battlefield, you gain life equal to the life you lost when it entered.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SOULGORGER_ORGG, "Soulgorger Orgg", "{3}{R}{R}", &["Nightmare", "Orgg"], 6, 6)
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::triggered(Trigger::this_enters(), vec![], Effect::seq(vec![
  Effect::LoseLife { player: PlayerRef::Controller, amount: Amount::Plus(Box::new(Amount::LifeOf(PlayerRef::Controller)), -1) }.named("lost"),
  // Rule 607.2e: remembered for the ability below.
  Effect::NoteNumber(Amount::named("lost")),
  ])).with_text("When this creature enters, you lose all but 1 life."))
    .with_ability(Ability::triggered(Trigger::this_leaves(), vec![], Effect::GainLife { player: PlayerRef::Controller, amount: Amount::ChosenNumber }).with_text("When this creature leaves the battlefield, you gain life equal to the life you lost when it entered."))
}
