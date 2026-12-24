use crate::ids::PERI_BROWN;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Peri Brown: The first historic spell you cast each turn has convoke. (Your creatures can help cast it. Each creature you tap while casting it pays for {1} or one mana of that creature's color.)
// Doctor's companion (You can have two commanders if the other is the Doctor.)
pub fn card() -> CardDefinition {
    let historic = || ObjectFilter::spell().historic();
    CardDefinition::creature(PERI_BROWN, "Peri Brown", "{3}{W}", &["Human"], 2, 3)
        .legendary()
        .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
            spells: historic().nth_among_spells_this_turn(1, historic()),
            ability: Box::new(Ability::Keyword(Keyword::Convoke)),
        }))
        .with_keywords(&[Keyword::DoctorsCompanion])
}
