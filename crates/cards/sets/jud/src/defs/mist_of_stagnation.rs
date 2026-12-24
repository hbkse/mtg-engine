use crate::helpers::*;
use crate::ids::MIST_OF_STAGNATION;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};
use mtg_engine_core::turn::Step;

// Mist of Stagnation: Permanents don't untap during their controllers' untap steps.
// At the beginning of each player's upkeep, that player chooses a permanent for each card in their graveyard, then untaps those permanents.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MIST_OF_STAGNATION, "Mist of Stagnation", "{3}{U}{U}")
    // Rule 502.3: a restriction on the untap step's untapping.
    .with_ability(Ability::Static(StaticAbility::Restriction { filter: ObjectFilter::permanent(), restriction: Restriction::DoesntUntap }))
    .with_ability(Ability::triggered(Trigger::step_begins(Step::Upkeep, Who::Any), vec![], Effect::seq(vec![
  Effect::ForEachPlayer { players: PlayerRef::Triggering, effect: Box::new(Effect::ChooseObjects { chooser: PlayerRef::ThatPlayer, filter: ObjectFilter::permanent(), count: count(ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::ThatPlayer)), add_to_chosen: false, per_type: false, up_to: false, together: vec![] }) }.named("chosen"),
  Effect::Untap(Objects::named("chosen")),
  ])).with_text("At the beginning of each player's upkeep, that player chooses a permanent for each card in their graveyard, then untaps those permanents."))
}
