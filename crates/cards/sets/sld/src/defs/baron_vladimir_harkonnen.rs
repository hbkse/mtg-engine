use crate::helpers::*;
use crate::ids::BARON_VLADIMIR_HARKONNEN;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Baron Vladimir Harkonnen: Whenever an opponent sacrifices a nontoken creature, you draw a card.
// {T}, Sacrifice another legendary creature: Target opponent sacrifices a nontoken creature of their choice and loses 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BARON_VLADIMIR_HARKONNEN, "Baron Vladimir Harkonnen", "{3}{U}{B}{R}", &["Human", "Noble"], 3, 5)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::Sacrificed)
                        .by(Who::Opponent)
                        .object(ObjectFilter::creature().token(false)),
                ),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever an opponent sacrifices a nontoken creature, you draw a card."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    Cost::Tap,
                    Cost::SacrificeMatching(creatures_you_control().supertype(Supertype::Legendary).other()),
                ],
                vec![TargetSpec::opponent()],
                Effect::seq(vec![
                    Effect::PlayerSacrifices {
                        player: PlayerRef::Target(0),
                        filter: ObjectFilter::creature().token(false),
                        count: Amount::Fixed(1),
                    },
                    lose(3, PlayerRef::Target(0)),
                ]),
            )
            .with_text("{T}, Sacrifice another legendary creature: Target opponent sacrifices a nontoken creature of their choice and loses 3 life."),
        )
}
