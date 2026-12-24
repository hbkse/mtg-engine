use crate::ids::ICHNEUMON_DRUID;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Ichneumon Druid: Whenever an opponent casts an instant spell other than the first instant spell that player casts each turn, this creature deals 4 damage to that player.
pub fn card() -> CardDefinition {
    let instant = || ObjectFilter::spell().with_type(CardType::Instant);
    CardDefinition::creature(
        ICHNEUMON_DRUID,
        "Ichneumon Druid",
        "{1}{G}{G}",
        &["Human", "Druid"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::Opponent,
                instant().nth_or_later_among_spells_this_turn(2, instant()),
            ),
            vec![],
            Effect::damage(4, PlayerRef::Triggering),
        )
        .with_text("Whenever an opponent casts an instant spell other than the first instant spell that player casts each turn, this creature deals 4 damage to that player."),
    )
}
