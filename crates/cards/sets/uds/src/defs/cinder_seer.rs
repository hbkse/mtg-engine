use crate::helpers::*;
use crate::ids::CINDER_SEER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Cinder Seer: {2}{R}, {T}: Reveal any number of red cards in your hand. This creature deals X damage to any target, where X is the number of cards revealed this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CINDER_SEER, "Cinder Seer", "{3}{R}", &["Human", "Wizard"], 1, 1)
.with_ability(Ability::activated(vec![mana("{2}{R}"), Cost::Tap], vec![TargetSpec::any_target()], Effect::seq(vec![reveal_any_number(cards_of(Color::Red)), Effect::DealDamage { from: Objects::This, to: DamageTo::Target(0), amount: cards_revealed() }])).with_text("{2}{R}, {T}: Reveal any number of red cards in your hand. This creature deals X damage to any target, where X is the number of cards revealed this way."))
}
