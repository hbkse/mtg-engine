use crate::helpers::*;
use crate::ids::DEVOTED_CARETAKER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Devoted Caretaker: {W}, {T}: Target permanent you control gains protection from instant spells and from sorcery spells until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DEVOTED_CARETAKER, "Devoted Caretaker", "{W}", &["Human", "Cleric"], 1, 2)
    .with_ability(Ability::activated(vec![mana("{W}"), Cost::Tap], vec![TargetSpec::object(ObjectFilter::permanent().you_control())], Effect::seq(vec![
  Effect::gain_ability(Objects::Target(0), Ability::ProtectionFrom(ObjectFilter::spell().with_type(CardType::Instant))),
  Effect::gain_ability(Objects::Target(0), Ability::ProtectionFrom(ObjectFilter::spell().with_type(CardType::Sorcery))),
  ])).with_text("{W}, {T}: Target permanent you control gains protection from instant spells and from sorcery spells until end of turn."))
}
