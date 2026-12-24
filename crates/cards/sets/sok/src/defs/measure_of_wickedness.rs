use crate::helpers::*;
use crate::ids::MEASURE_OF_WICKEDNESS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Measure of Wickedness: At the beginning of your end step, sacrifice this enchantment and you lose 8 life.
// Whenever another card is put into your graveyard from anywhere, target opponent gains control of this enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MEASURE_OF_WICKEDNESS, "Measure of Wickedness", "{3}{B}")
.with_ability(Ability::triggered(Trigger::your_end_step(), vec![], Effect::seq(vec![Effect::sacrifice(Objects::This), lose(8, PlayerRef::Controller)])).with_text("At the beginning of your end step, sacrifice this enchantment and you lose 8 life."))
.with_ability(Ability::triggered(Trigger::put_into_graveyard_from(ObjectFilter::card_in_graveyard().you_own().token(false).other(), FilterZone::Any),
    vec![TargetSpec::opponent()], Effect::GainControl { what: Objects::This, player: PlayerRef::Target(0), until_end_of_turn: false }).with_text("Whenever another card is put into your graveyard from anywhere, target opponent gains control of this enchantment."))
}
