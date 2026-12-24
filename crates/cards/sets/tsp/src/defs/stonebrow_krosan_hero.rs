use crate::ids::STONEBROW_KROSAN_HERO;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Stonebrow, Krosan Hero: Trample
// Whenever a creature you control with trample attacks, it gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STONEBROW_KROSAN_HERO,
        "Stonebrow, Krosan Hero",
        "{3}{R}{G}",
        &["Centaur", "Warrior"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::attacks(
                ObjectFilter::creature()
                    .you_control()
                    .with_keyword(Keyword::Trample),
            ),
            vec![],
            Effect::pump(Objects::Triggering, 2, 2),
        )
        .with_text("Whenever a creature you control with trample attacks, it gets +2/+2 until end of turn."),
    )
}
