use crate::helpers::*;
use crate::ids::WORMFANG_DRAKE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Wormfang Drake: Flying
// When this creature enters, sacrifice it unless you exile a creature you control other than this creature.
// When this creature leaves the battlefield, return the exiled card to the battlefield under its owner's control.
pub fn card() -> CardDefinition {
    let others = || creatures_you_control().other();
    CardDefinition::creature(WORMFANG_DRAKE, "Wormfang Drake", "{2}{U}", &["Nightmare", "Drake"], 3, 4)
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::triggered(Trigger::this_enters(), vec![], unless_paid(PlayerRef::Controller, ResolutionCost::Perform { effect: Box::new(Effect::seq(vec![Effect::choose_objects(PlayerRef::Controller, others(), 1).named("chosen"), Effect::ExileWithSource(Objects::named("chosen"))])), payable: Some(one_exists(others())) }, Effect::sacrifice(Objects::This))).with_text("When this creature enters, sacrifice it unless you exile a creature you control other than this creature."))
    // Rule 607.2a: linked to the ability above.
    .with_ability(Ability::triggered(Trigger::this_leaves(), vec![], return_exiled_cards()).with_text("When this creature leaves the battlefield, return the exiled card to the battlefield under its owner's control."))
}
