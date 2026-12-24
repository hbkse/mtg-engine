use crate::helpers::*;
use crate::ids::EXTRAPLANAR_LENS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::ManaProduce;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::That;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::SharedQuality;
use mtg_engine_core::target::TargetSpec;

// Extraplanar Lens: Imprint — When this artifact enters, you may exile target land you control.
// Whenever a land with the same name as the exiled card is tapped for mana, its controller adds one mana of any type that land produced.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(EXTRAPLANAR_LENS, "Extraplanar Lens", "{3}")
.with_ability(Ability::triggered(Trigger::this_enters(), vec![TargetSpec::object(land().you_control())], Effect::Optional { effect: Box::new(Effect::ExileWithSource(Objects::Target(0))) }).with_text("Imprint — When this artifact enters, you may exile target land you control."))
// Rule 605.1b: a triggered mana ability.
.with_ability(Ability::triggered(Trigger::TappedForMana(land().shares(SharedQuality::Name, ObjectFilter::card_in_exile().exiled_with_source())), vec![], Effect::ForEachPlayer { players: PlayerRef::ControllerOf(That::Triggering), effect: Box::new(Effect::produce(ManaProduce::OneOfTypesProduced)) }).with_text("Whenever a land with the same name as the exiled card is tapped for mana, its controller adds one mana of any type that land produced."))
}
