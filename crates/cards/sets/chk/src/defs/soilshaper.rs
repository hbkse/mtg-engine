use crate::helpers::*;
use crate::ids::SOILSHAPER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Soilshaper: Whenever you cast a Spirit or Arcane spell, target land becomes a 3/3 creature until end of turn. It's still a land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SOILSHAPER, "Soilshaper", "{1}{G}", &["Spirit"], 1, 1)
.with_ability(Ability::triggered(you_cast_spirit_or_arcane(), vec![TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Land))], Effect::until_end_of_turn(Objects::Target(0), ContinuousEffectKind::Characteristics(CharacteristicChanges { add_types: vec![CardType::Creature], set_base_pt: Some((3, 3)), ..Default::default() }))).with_text("Whenever you cast a Spirit or Arcane spell, target land becomes a 3/3 creature until end of turn. It's still a land."))
}
