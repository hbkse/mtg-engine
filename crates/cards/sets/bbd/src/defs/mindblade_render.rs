use crate::helpers::lose;
use crate::ids::MINDBLADE_RENDER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Mindblade Render: Whenever your opponents are dealt combat damage, if any of that damage was dealt by a Warrior, you draw a card and you lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MINDBLADE_RENDER,
        "Mindblade Render",
        "{1}{B}",
        &["Azra", "Warrior"],
        1,
        3,
    )
    // Rules 510.2 / 603.2c: once for all the combat damage dealt at the same
    // time, however many Warriors dealt it.
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::player_dealt_damage(Who::Opponent, Some(true))
                    .source(ObjectFilter::in_zone(FilterZone::Any).subtype("Warrior")),
            ),
            vec![],
            Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
        )
        .with_text("Whenever your opponents are dealt combat damage, if any of that damage was dealt by a Warrior, you draw a card and you lose 1 life."),
    )
}
