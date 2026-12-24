use crate::helpers::*;
use crate::ids::MEPHIDROSS_VAMPIRE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::DamageRecipient;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Mephidross Vampire: Flying
// Each creature you control is a Vampire in addition to its other creature types and has "Whenever this creature deals damage to a creature, put a +1/+1 counter on this creature."
pub fn card() -> CardDefinition {
    CardDefinition::creature(MEPHIDROSS_VAMPIRE, "Mephidross Vampire", "{4}{B}{B}", &["Vampire"], 3, 4)
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::Static(StaticAbility::SetCharacteristics { filter: creatures_you_control(), changes: CharacteristicChanges { add_subtypes: strings(&["Vampire"]), ..Default::default() } }))
.with_ability(have(creatures_you_control(), Ability::triggered(Trigger::deals_damage(ObjectFilter::attached_self(), None, DamageRecipient::Creature), vec![], plus_one_counter_on(Objects::This)).with_text("Whenever this creature deals damage to a creature, put a +1/+1 counter on this creature.")))
}
