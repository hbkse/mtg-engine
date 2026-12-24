use crate::helpers::*;
use crate::ids::TOSHIRO_UMEZAWA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Toshiro Umezawa: Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)
// Whenever a creature an opponent controls dies, you may cast target instant card from your graveyard. If that spell would be put into a graveyard, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TOSHIRO_UMEZAWA, "Toshiro Umezawa", "{1}{B}{B}", &["Human", "Samurai"], 2, 2)
.legendary()
.with_ability(Ability::bushido(1))
.with_ability(Ability::triggered(Trigger::dies(opponents_creature()), vec![TargetSpec::object(ObjectFilter::card_in_graveyard().with_type(CardType::Instant).you_own())], Effect::cast_any_number(Objects::Target(0), false).exiled_instead_of_graveyard()).with_text("Whenever a creature an opponent controls dies, you may cast target instant card from your graveyard. If that spell would be put into a graveyard, exile it instead."))
}
