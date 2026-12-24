use crate::helpers::*;
use crate::ids::STRONG_THE_BRUTISH_THESPIAN;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Strong, the Brutish Thespian: Ward {2}
// Enrage — Whenever Strong is dealt damage, you get three rad counters and put three +1/+1 counters on Strong.
// You gain life rather than lose life from radiation.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STRONG_THE_BRUTISH_THESPIAN, "Strong, the Brutish Thespian", "{4}{G}{G}", &["Mutant", "Berserker"], 7, 7)
        .legendary()
        .with_ability(Ability::ward("{2}", 0))
        .with_ability(
            Ability::triggered(
                Trigger::dealt_damage(ObjectFilter::attached_self()),
                vec![],
                Effect::seq(vec![
                    Effect::rad_counters(PlayerRef::Controller, 3),
                    plus_one(Objects::This, 3),
                ]),
            )
            .with_text("Enrage — Whenever Strong is dealt damage, you get three rad counters and put three +1/+1 counters on Strong."),
        )
        // Rule 729.1a.
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::LifeLostFromRadiation { who: Who::You },
            instead: Instead::Effect(Box::new(Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::EventAmount,
            })),
        }))
}
