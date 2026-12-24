use crate::ids::GRYFF_RIDER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Gryff Rider: Flying
// Training (Whenever this creature attacks with another creature with greater power, put a +1/+1 counter on this creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRYFF_RIDER,
        "Gryff Rider",
        "{2}{W}",
        &["Human", "Knight"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::training())
}
