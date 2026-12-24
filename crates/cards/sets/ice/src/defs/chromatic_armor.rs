use crate::helpers::*;
use crate::ids::CHROMATIC_ARMOR;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Chromatic Armor: Enchant creature
// As this Aura enters, choose a color.
// This Aura enters with a sleight counter on it.
// Prevent all damage that would be dealt to enchanted creature by sources of the last chosen color.
// {X}: Put a sleight counter on this Aura and choose a color. X is the number of sleight counters on this Aura.
pub fn card() -> CardDefinition {
    CardDefinition::aura(CHROMATIC_ARMOR,"Chromatic Armor","{1}{W}{U}",ObjectFilter::creature())
.with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
.with_ability(Ability::Static(StaticAbility::EntersWithCounters { filter: ObjectFilter::attached_self(), counter: named("sleight"), count: Amount::Fixed(1), condition: None }))
.with_ability(
// Rule 609.7c: a source of that color wherever it is.
Ability::Static(StaticAbility::Prevent { combat: None, to: Some(ObjectFilter::attached()), to_player: None, from: Some(ObjectFilter::in_zone(FilterZone::Any).chosen_color()), amount: Default::default(), then: None }))
.with_ability(
// Rule 107.3c: the text defines X.
Ability::activated(vec![mana("{X}")], vec![], Effect::seq(vec![put_counters(Objects::This, named("sleight"), 1), Effect::ChooseColor])).with_x_is(Amount::Quantity { of: Objects::This, what: Quantity::Counters(named("sleight")) }).with_text("{X}: Put a sleight counter on this Aura and choose a color. X is the number of sleight counters on this Aura."))
}
