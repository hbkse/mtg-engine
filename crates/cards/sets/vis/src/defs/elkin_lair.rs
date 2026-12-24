use crate::ids::ELKIN_LAIR;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects, PlayTerms, PlayUntil, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};
use mtg_engine_core::turn::Step;

// Elkin Lair: At the beginning of each player's upkeep, that player exiles a card at random from their hand. The player may play that card this turn. At the beginning of the next end step, if the player hasn't played the card, they put it into their graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ELKIN_LAIR, "Elkin Lair", "{3}{R}")
        .with_supertype(Supertype::World)
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::Any),
                vec![],
                Effect::seq(vec![
                    Effect::ChooseAtRandom {
                        among: Objects::Matching(
                            ObjectFilter::card_in_hand().owned_by(ControllerFilter::ActivePlayer),
                        ),
                        filter: ObjectFilter::in_zone(FilterZone::Any),
                        count: 1,
                    }
                    .named("chosen"),
                    Effect::exile(Objects::named("chosen")).named("exiled"),
                    Effect::MayPlay {
                        what: Objects::named("exiled"),
                        choose: None,
                        until: PlayUntil::EndOfTurn,
                        free: false,
                        cast_only: false,
                        terms: PlayTerms {
                            player: Some(PlayerRef::ActivePlayer),
                            ..Default::default()
                        },
                    },
                    Effect::delayed(
                        DelayedAt::NextEndStep,
                        Effect::PutIntoGraveyard(Objects::named("exiled")),
                    ),
                ]),
            )
            .with_text("At the beginning of each player's upkeep, that player exiles a card at random from their hand. The player may play that card this turn. At the beginning of the next end step, if the player hasn't played the card, they put it into their graveyard."),
        )
}
