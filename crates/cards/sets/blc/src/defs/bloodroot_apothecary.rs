use crate::helpers::*;
use crate::ids::BLOODROOT_APOTHECARY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Bloodroot Apothecary: Toxic 2 (Players dealt combat damage by this creature also get two poison counters. A player with ten or more poison counters loses the game.)
// When this creature enters, you and target opponent each create a Treasure token.
// Whenever an opponent sacrifices a noncreature token, that player gets two poison counters.
pub fn card() -> CardDefinition {
    let treasure = |player| {
        Effect::create_tokens_for(player, token("blb", token_ids::TREASURE), Amount::Fixed(1))
    };
    CardDefinition::creature(
        BLOODROOT_APOTHECARY,
        "Bloodroot Apothecary",
        "{2}{G}",
        &["Squirrel", "Druid"],
        3,
        3,
    )
    .with_ability(Ability::toxic(2))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::create_together(vec![
                treasure(PlayerRef::Controller),
                treasure(PlayerRef::Target(0)),
            ]),
        )
        .with_text("When this creature enters, you and target opponent each create a Treasure token."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Sacrificed)
                    .by(Who::Opponent)
                    .object(
                        ObjectFilter::in_zone(FilterZone::Any)
                            .token(true)
                            .not_type(CardType::Creature),
                    ),
            ),
            vec![],
            Effect::poison_counters(PlayerRef::Triggering, 2),
        )
        .with_text("Whenever an opponent sacrifices a noncreature token, that player gets two poison counters."),
    )
}
