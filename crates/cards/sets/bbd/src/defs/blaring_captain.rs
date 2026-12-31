use crate::ids::BLARING_CAPTAIN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Blaring Captain: Partner with Blaring Recruiter (When this creature enters, target player may put Blaring Recruiter into their hand from their library, then shuffle.)
// Whenever this creature attacks, attacking Warriors get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLARING_CAPTAIN,
        "Blaring Captain",
        "{3}{B}",
        &["Azra", "Warrior"],
        2,
        2,
    )
    // Rule 702.124j.
    .partner_with("Blaring Recruiter")
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::pump(
                Objects::Matching(ObjectFilter::permanent().subtype("Warrior").attacking()),
                1,
                1,
            ),
        )
        .with_text(
            "Whenever this creature attacks, attacking Warriors get +1/+1 until end of turn.",
        ),
    )
}
