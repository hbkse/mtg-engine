use crate::ids::DRAGON_BELL_MONK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Dragon Bell Monk: Vigilance / Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRAGON_BELL_MONK,
        "Dragon Bell Monk",
        "{2}{W}",
        &["Human", "Monk"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::prowess())
}
