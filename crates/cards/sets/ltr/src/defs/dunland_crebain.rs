use crate::ids::DUNLAND_CREBAIN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Dunland Crebain: Flying
// When this creature enters, amass Orcs 2. (Put two +1/+1 counters on an Army you control. It's also an Orc. If you don't control an Army, create a 0/0 black Orc Army creature token first.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DUNLAND_CREBAIN,
        "Dunland Crebain",
        "{2}{B}",
        &["Bird", "Horror"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::amass_you("Orc", 2))
            .with_text("When this creature enters, amass Orcs 2."),
    )
}
