use crate::ids::TORMENTED_HERO;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Tormented Hero: This creature enters tapped.
// Heroic — Whenever you cast a spell that targets this creature, each opponent loses 1 life. You gain life equal to the life lost this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TORMENTED_HERO, "Tormented Hero", "{B}", &["Human", "Warrior"], 2, 1)
        .with_ability(Ability::enters_tapped())
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, ObjectFilter::spell().targeting_source()),
                vec![],
                Effect::seq(vec![
                    Effect::LoseLife {
                        player: PlayerRef::EachOpponent,
                        amount: Amount::Fixed(1),
                    }.named("life"),
                    Effect::GainLife {
                        player: PlayerRef::Controller,
                        amount: Amount::named("life"),
                    },
                ]),
            )
            .with_text("Heroic — Whenever you cast a spell that targets this creature, each opponent loses 1 life. You gain life equal to the life lost this way."),
        )
}
