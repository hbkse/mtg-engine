use crate::ids::ADORNED_POUNCER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
// Double strike
// Eternalize {3}{W}{W} ({3}{W}{W}, Exile this card from your graveyard: Create a token that's a copy of it, except it's a 4/4 black Zombie Cat with no mana cost. Eternalize only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ADORNED_POUNCER, "Adorned Pouncer", "{1}{W}", &["Cat"], 1, 1)
        .with_keywords(&[Keyword::DoubleStrike])
        .with_ability(Ability::eternalize("{3}{W}{W}"))
}
