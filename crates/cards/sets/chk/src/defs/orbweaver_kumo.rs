use crate::helpers::*;
use crate::ids::ORBWEAVER_KUMO;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;

// Orbweaver Kumo: Reach (This creature can block creatures with flying.)
// Whenever you cast a Spirit or Arcane spell, this creature gains forestwalk until end of turn. (It can't be blocked as long as defending player controls a Forest.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ORBWEAVER_KUMO, "Orbweaver Kumo", "{4}{G}{G}", &["Spirit"], 3, 4)
.with_keywords(&[Keyword::Reach])
.with_ability(Ability::triggered(you_cast_spirit_or_arcane(), vec![], Effect::gain_keyword(Objects::This, Keyword::Forestwalk)).with_text("Whenever you cast a Spirit or Arcane spell, this creature gains forestwalk until end of turn. (It can't be blocked as long as defending player controls a Forest.)"))
}
