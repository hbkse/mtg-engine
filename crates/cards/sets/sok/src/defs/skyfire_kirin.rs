use crate::helpers::*;
use crate::ids::SKYFIRE_KIRIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Skyfire Kirin: Flying
// Whenever you cast a Spirit or Arcane spell, you may gain control of target creature with that spell's mana value until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SKYFIRE_KIRIN, "Skyfire Kirin", "{2}{R}{R}", &["Kirin", "Spirit"], 3, 3)
.legendary()
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::triggered(you_cast_spirit_or_arcane(), vec![TargetSpec::object(ObjectFilter::creature().mana_value_amount(that_spells_mana_value()))], Effect::Optional { effect: Box::new(Effect::GainControl { what: Objects::Target(0), player: PlayerRef::Controller, until_end_of_turn: true }) }).with_text("Whenever you cast a Spirit or Arcane spell, you may gain control of target creature with that spell's mana value until end of turn."))
}
