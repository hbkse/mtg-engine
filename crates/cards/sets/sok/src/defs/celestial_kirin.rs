use crate::helpers::*;
use crate::ids::CELESTIAL_KIRIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Celestial Kirin: Flying
// Whenever you cast a Spirit or Arcane spell, destroy all permanents with that spell's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CELESTIAL_KIRIN, "Celestial Kirin", "{2}{W}{W}", &["Kirin", "Spirit"], 3, 3)
.legendary()
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::triggered(you_cast_spirit_or_arcane(), vec![], Effect::Destroy(Objects::Matching(ObjectFilter::permanent().mana_value_amount(that_spells_mana_value())))).with_text("Whenever you cast a Spirit or Arcane spell, destroy all permanents with that spell's mana value."))
}
