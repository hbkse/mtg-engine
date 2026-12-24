use crate::helpers::*;
use crate::ids::SHANID_SLEEPERS_SCOURGE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Shanid, Sleepers' Scourge: Menace
// Other legendary creatures you control have menace.
// Whenever you play a legendary land or cast a legendary spell, you draw a card and you lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHANID_SLEEPERS_SCOURGE,
        "Shanid, Sleepers' Scourge",
        "{1}{R}{W}{B}",
        &["Human", "Knight"],
        2,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace])
    .with_ability(Ability::grant(
        creatures_you_control()
            .supertype(Supertype::Legendary)
            .other(),
        Keyword::Menace,
    ))
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::On(
                    EventFilter::new(EventKind::LandPlayed)
                        .by(Who::You)
                        .object(ObjectFilter::permanent().supertype(Supertype::Legendary)),
                ),
                Trigger::casts(
                    Who::You,
                    ObjectFilter::spell().supertype(Supertype::Legendary),
                ),
            ]),
            vec![],
            Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
        )
        .with_text("Whenever you play a legendary land or cast a legendary spell, you draw a card and you lose 1 life."),
    )
}
