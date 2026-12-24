use crate::helpers::ice_age::only_if;
use crate::ids::NATURES_CHOSEN;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Nature's Chosen: Enchant creature you control
// {0}: Untap enchanted creature. Activate only during your turn and only once each turn.
// Tap enchanted creature: Untap target artifact, creature, or land. Activate only if enchanted creature is white and untapped and only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::aura(NATURES_CHOSEN,"Nature's Chosen","{G}",ObjectFilter::creature().you_control())
.with_ability(only_if(Ability::activated_once_per_turn(vec![], vec![], Effect::Untap(Objects::Attached)), Condition::YourTurn).with_text("{0}: Untap enchanted creature. Activate only during your turn and only once each turn."))
.with_ability(Ability::Activated(ActivatedAbility { once_per_turn: true, condition: Some(Condition::Matches { what: Objects::Attached, filter: ObjectFilter::creature().color(Color::White) }), ..ActivatedAbility::new(vec![Cost::tap_matching(ObjectFilter::attached().tapped(false), 1)], vec![TargetSpec::object(ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Creature, CardType::Land]))], Effect::Untap(Objects::Target(0))) }).with_text("Tap enchanted creature: Untap target artifact, creature, or land. Activate only if enchanted creature is white and untapped and only once each turn."))
}
