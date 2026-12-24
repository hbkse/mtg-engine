use crate::helpers::*;
use crate::ids::JADE_IDOL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::state::ContinuousEffectKind;

// Jade Idol: Whenever you cast a Spirit or Arcane spell, this artifact becomes a 4/4 Spirit artifact creature until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(JADE_IDOL, "Jade Idol", "{4}")
.with_ability(Ability::triggered(you_cast_spirit_or_arcane(), vec![], Effect::until_end_of_turn(Objects::This, ContinuousEffectKind::Characteristics(CharacteristicChanges { add_types: vec![CardType::Artifact, CardType::Creature], add_subtypes: strings(&["Spirit"]), set_base_pt: Some((4, 4)), ..Default::default() }))).with_text("Whenever you cast a Spirit or Arcane spell, this artifact becomes a 4/4 Spirit artifact creature until end of turn."))
}
