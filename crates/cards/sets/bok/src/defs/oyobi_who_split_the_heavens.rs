use crate::helpers::*;
use crate::ids::OYOBI_WHO_SPLIT_THE_HEAVENS;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Oyobi, Who Split the Heavens: Flying
// Whenever you cast a Spirit or Arcane spell, create a 3/3 white Spirit creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(OYOBI_WHO_SPLIT_THE_HEAVENS, "Oyobi, Who Split the Heavens", "{6}{W}", &["Spirit"], 3, 6)
.legendary()
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::triggered(you_cast_spirit_or_arcane(), vec![], Effect::create_tokens(token("bok", token_ids::SPIRIT_3_3_WHITE_FLYING), 1)).with_text("Whenever you cast a Spirit or Arcane spell, create a 3/3 white Spirit creature token with flying."))
}
