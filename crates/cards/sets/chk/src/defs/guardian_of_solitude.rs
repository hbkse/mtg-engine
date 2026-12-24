use crate::helpers::*;
use crate::ids::GUARDIAN_OF_SOLITUDE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Guardian of Solitude: Whenever you cast a Spirit or Arcane spell, target creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GUARDIAN_OF_SOLITUDE, "Guardian of Solitude", "{1}{U}", &["Spirit"], 1, 2)
.with_ability(Ability::triggered(you_cast_spirit_or_arcane(), vec![TargetSpec::creature()], Effect::gain_keyword(Objects::Target(0), Flying)).with_text("Whenever you cast a Spirit or Arcane spell, target creature gains flying until end of turn."))
}
