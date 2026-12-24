use crate::ids::MAMMOTH_HARNESS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Mammoth Harness: Enchant creature
// Enchanted creature loses flying.
// Whenever enchanted creature blocks or becomes blocked by a creature, the other creature gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::aura(MAMMOTH_HARNESS,"Mammoth Harness","{3}{G}",ObjectFilter::creature())
.with_ability(Ability::Static(StaticAbility::SetCharacteristics { filter: ObjectFilter::attached(), changes: CharacteristicChanges { lose_keywords: vec![Keyword::Flying], ..Default::default() } }))
.with_ability(Ability::triggered(Trigger::AnyOf(vec![Trigger::Blocks { what: ObjectFilter::attached(), each_creature: true, blocked: None }, Trigger::BecomesBlocked { what: ObjectFilter::attached(), each_creature: true, by: None }]), vec![], Effect::gain_keyword(Objects::Triggering, Keyword::FirstStrike)).with_text("Whenever enchanted creature blocks or becomes blocked by a creature, the other creature gains first strike until end of turn."))
}
