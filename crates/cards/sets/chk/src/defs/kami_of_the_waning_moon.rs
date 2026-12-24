use crate::helpers::*;
use crate::ids::KAMI_OF_THE_WANING_MOON;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Kami of the Waning Moon: Flying
// Whenever you cast a Spirit or Arcane spell, target creature gains fear until end of turn. (It can't be blocked except by artifact creatures and/or black creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(KAMI_OF_THE_WANING_MOON, "Kami of the Waning Moon", "{2}{B}", &["Spirit"], 1, 1)
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::triggered(you_cast_spirit_or_arcane(), vec![TargetSpec::creature()], Effect::gain_keyword(Objects::Target(0), Keyword::Fear)).with_text("Whenever you cast a Spirit or Arcane spell, target creature gains fear until end of turn. (It can't be blocked except by artifact creatures and/or black creatures.)"))
}
