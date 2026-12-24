use crate::helpers::*;
use crate::ids::KODAMA_OF_THE_SOUTH_TREE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Kodama of the South Tree: Whenever you cast a Spirit or Arcane spell, each other creature you control gets +1/+1 and gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KODAMA_OF_THE_SOUTH_TREE, "Kodama of the South Tree", "{2}{G}{G}", &["Spirit"], 4, 4)
.legendary()
.with_ability(Ability::triggered(you_cast_spirit_or_arcane(), vec![], pump_and_grant(Objects::Matching(creatures_you_control().other()), 1, 1, Keyword::Trample)).with_text("Whenever you cast a Spirit or Arcane spell, each other creature you control gets +1/+1 and gains trample until end of turn."))
}
