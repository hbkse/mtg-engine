use crate::helpers::*;
use crate::ids::KAMI_OF_TATTERED_SHOJI;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;

// Kami of Tattered Shoji: Whenever you cast a Spirit or Arcane spell, this creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KAMI_OF_TATTERED_SHOJI, "Kami of Tattered Shoji", "{4}{W}", &["Spirit"], 2, 5)
.with_ability(Ability::triggered(you_cast_spirit_or_arcane(), vec![], Effect::gain_keyword(Objects::This, Flying)).with_text("Whenever you cast a Spirit or Arcane spell, this creature gains flying until end of turn."))
}
