use crate::helpers::*;
use crate::ids::WORMFANG_CRAB;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Wormfang Crab: This creature can't be blocked.
// When this creature enters, an opponent chooses a permanent you control other than this creature and exiles it.
// When this creature leaves the battlefield, return the exiled card to the battlefield under its owner's control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WORMFANG_CRAB, "Wormfang Crab", "{3}{U}", &["Nightmare", "Crab"], 3, 6)
    .with_ability(Ability::Static(StaticAbility::Restriction { filter: ObjectFilter::attached_self(), restriction: Restriction::CantBeBlocked }))
    .with_ability(Ability::triggered(Trigger::this_enters(), vec![], Effect::seq(vec![
  Effect::ForEachPlayer { players: PlayerRef::EachOpponent, effect: Box::new(Effect::choose_objects(PlayerRef::ThatPlayer, ObjectFilter::permanent().you_control().other(), 1)) }.named("chosen"),
  Effect::ExileWithSource(Objects::named("chosen")),
  ])).with_text("When this creature enters, an opponent chooses a permanent you control other than this creature and exiles it."))
    // Rule 607.2a: linked to the ability above.
    .with_ability(Ability::triggered(Trigger::this_leaves(), vec![], return_exiled_cards()).with_text("When this creature leaves the battlefield, return the exiled card to the battlefield under its owner's control."))
}
