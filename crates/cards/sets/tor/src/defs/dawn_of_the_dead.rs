use crate::helpers::*;
use crate::ids::DAWN_OF_THE_DEAD;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Dawn of the Dead: At the beginning of your upkeep, you lose 1 life.
// At the beginning of your upkeep, you may return target creature card from your graveyard to the battlefield. That creature gains haste until end of turn. Exile it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DAWN_OF_THE_DEAD, "Dawn of the Dead", "{2}{B}{B}{B}")
    .with_ability(Ability::triggered(Trigger::your_upkeep(), vec![], lose(1, PlayerRef::Controller)).with_text("At the beginning of your upkeep, you lose 1 life."))
    .with_ability(Ability::triggered(Trigger::your_upkeep(), vec![TargetSpec::object(creature_card_in_your_graveyard())], may(Effect::seq(vec![
  Effect::put_onto_battlefield(Objects::Target(0)).named("entered"),
  Effect::gain_keyword(Objects::named("entered"), Keyword::Haste),
  // Rule 603.7c: that creature.
  at_next_end_step(Effect::exile(Objects::named("entered"))),
  ]))).with_text("At the beginning of your upkeep, you may return target creature card from your graveyard to the battlefield. That creature gains haste until end of turn. Exile it at the beginning of the next end step."))
}
