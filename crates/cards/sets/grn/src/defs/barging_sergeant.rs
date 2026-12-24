use crate::ids::BARGING_SERGEANT;
use mtg_engine_core::ability::{Ability, Keyword::Haste};
use mtg_engine_core::card::CardDefinition;

// Barging Sergeant: Haste
// Mentor (Whenever this creature attacks, put a +1/+1 counter on target attacking creature with lesser power.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BARGING_SERGEANT,
        "Barging Sergeant",
        "{4}{R}",
        &["Minotaur", "Soldier"],
        4,
        2,
    )
    .with_keywords(&[Haste])
    .with_ability(Ability::mentor())
}
