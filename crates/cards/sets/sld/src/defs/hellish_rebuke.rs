use crate::ids::HELLISH_REBUKE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Hellish Rebuke: Until end of turn, permanents your opponents control gain "When this permanent deals damage to the player who cast Hellish Rebuke, sacrifice this permanent. You lose 2 life."
pub fn card() -> CardDefinition {
    CardDefinition::instant(HELLISH_REBUKE, "Hellish Rebuke", "{2}{B}").spell(
        vec![],
        // Rule 611.2c: the permanents they control as this resolves.
        Effect::gain_ability(
            Objects::Matching(ObjectFilter::permanent().opponent_controls()),
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::DamageDealt)
                        .source(ObjectFilter::attached_self())
                        .with(EventPredicate::PlayerIs(PlayerRef::CasterOfGranter)),
                ),
                vec![],
                Effect::seq(vec![
                    Effect::sacrifice(Objects::This),
                    Effect::LoseLife {
                        player: PlayerRef::Controller,
                        amount: Amount::Fixed(2),
                    },
                ]),
            )
            .with_text("When this permanent deals damage to the player who cast Hellish Rebuke, sacrifice this permanent. You lose 2 life."),
        ),
    )
}
