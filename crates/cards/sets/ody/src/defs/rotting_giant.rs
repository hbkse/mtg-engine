use crate::helpers::*;
use crate::ids::ROTTING_GIANT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Rotting Giant: Whenever this creature attacks or blocks, sacrifice it unless you exile a card from your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ROTTING_GIANT, "Rotting Giant", "{1}{B}", &["Zombie", "Giant"], 3, 3)
    .with_ability(Ability::triggered(Trigger::AnyOf(vec![Trigger::this_attacks(), Trigger::Blocks { what: ObjectFilter::attached_self(), each_creature: false, blocked: None }]), vec![], unless_paid(PlayerRef::Controller, exiling_cards(PlayerRef::Controller, ObjectFilter::card_in_graveyard().you_own(), 1), Effect::sacrifice(Objects::This))).with_text("Whenever this creature attacks or blocks, sacrifice it unless you exile a card from your graveyard."))
}
