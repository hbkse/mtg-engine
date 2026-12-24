use crate::ids::DRAGONBORN_CHAMPION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::event::EventPredicate;
use mtg_engine_core::target::*;

// Dragonborn Champion: Trample
// Whenever a source you control deals 5 or more damage to a player, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRAGONBORN_CHAMPION,
        "Dragonborn Champion",
        "{2}{R}{G}",
        &["Dragon", "Warrior"],
        5,
        3,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            // Rule 120.2: one source's damage to one player, at one time.
            Trigger::On(
                EventFilter::player_dealt_damage(Who::Any, None)
                    .source(ObjectFilter::in_zone(FilterZone::Any).you_control())
                    .with(EventPredicate::AmountAtLeast(5)),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text(
            "Whenever a source you control deals 5 or more damage to a player, draw a card.",
        ),
    )
}
