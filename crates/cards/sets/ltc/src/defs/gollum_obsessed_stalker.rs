use crate::ids::GOLLUM_OBSESSED_STALKER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Gollum, Obsessed Stalker: Skulk (This creature can't be blocked by creatures with greater power.)
// At the beginning of your end step, each opponent dealt combat damage this game by a creature named Gollum, Obsessed Stalker loses life equal to the amount of life you gained this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GOLLUM_OBSESSED_STALKER, "Gollum, Obsessed Stalker", "{1}{B}", &["Halfling", "Horror"], 1, 1)
        .legendary()
        .with_ability(Ability::skulk())
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                // Whoever controlled the creature then; named as it was
                // when it dealt the damage.
                Effect::when(
                    Condition::Happened {
                        event: EventFilter::player_dealt_damage(Who::Opponent, Some(true)).source(
                            ObjectFilter::in_zone(FilterZone::Any).named("Gollum, Obsessed Stalker"),
                        ),
                        window: Window::ThisGame,
                    },
                    Effect::LoseLife {
                        player: PlayerRef::EachOpponent,
                        amount: Amount::life_gained_this_turn(),
                    },
                ),
            )
            .with_text("At the beginning of your end step, each opponent dealt combat damage this game by a creature named Gollum, Obsessed Stalker loses life equal to the amount of life you gained this turn."),
        )
}
