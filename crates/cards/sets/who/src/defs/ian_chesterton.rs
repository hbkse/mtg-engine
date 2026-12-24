use crate::ids::IAN_CHESTERTON;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Ian Chesterton: Science Teacher — Each Saga spell you cast has replicate. The replicate cost is equal to its mana cost. (When you cast that Saga, copy it for each time you paid its replicate cost. Copies of Saga spells become tokens.)
// Doctor's companion (You can have two commanders if the other is the Doctor.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IAN_CHESTERTON,
        "Ian Chesterton",
        "{2}{W}",
        &["Human", "Scientist"],
        2,
        3,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
        spells: ObjectFilter::spell().subtype("Saga"),
        ability: Box::new(Ability::replicate_its_mana_cost()),
    }))
    .with_keywords(&[Keyword::DoctorsCompanion])
}
