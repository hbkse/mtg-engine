use crate::helpers::*;
use crate::ids::GURZIGOST;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Gurzigost: At the beginning of your upkeep, sacrifice this creature unless you put two cards from your graveyard on the bottom of your library.
// {G}{G}, Discard a card: You may have this creature assign its combat damage this turn as though it weren't blocked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GURZIGOST, "Gurzigost", "{3}{G}{G}", &["Beast"], 6, 8)
    .with_ability(Ability::triggered(Trigger::your_upkeep(), vec![], unless_paid(PlayerRef::Controller, putting_cards_on_the_bottom(2), Effect::sacrifice(Objects::This))).with_text("At the beginning of your upkeep, sacrifice this creature unless you put two cards from your graveyard on the bottom of your library."))
    .with_ability(Ability::activated(vec![mana("{G}{G}"), Cost::DiscardCard], vec![], may(Effect::this_turn_only(StaticAbility::AssignCombatDamageAsThoughUnblocked { filter: ObjectFilter::attached_self(), forced: true }))).with_text("{G}{G}, Discard a card: You may have this creature assign its combat damage this turn as though it weren't blocked."))
}
