use crate::ids::ARCHFIEND_OF_SPITE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Archfiend of Spite: Flying
// Whenever a source an opponent controls deals damage to this creature, that source's controller loses that much life unless they sacrifice that many permanents of their choice.
// Madness {3}{B}{B} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ARCHFIEND_OF_SPITE, "Archfiend of Spite", "{5}{B}{B}", &["Demon"], 6, 6)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        // Once for each source (rule 603.2c).
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::DamageDealt)
                    .object(ObjectFilter::attached_self())
                    .source(ObjectFilter::in_zone(FilterZone::Any).opponent_controls()),
            ),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOf(That::TriggeringOther),
                // Rule 118.3: with fewer permanents it can't be paid.
                cost: ResolutionCost::Times {
                    cost: Box::new(ResolutionCost::Sacrifice {
                        filter: ObjectFilter::permanent(),
                    }),
                    times: Amount::EventAmount,
                },
                then: None,
                otherwise: Some(Box::new(Effect::LoseLife {
                    player: PlayerRef::ControllerOf(That::TriggeringOther),
                    amount: Amount::EventAmount,
                })),
            },
        )
        .with_text("Whenever a source an opponent controls deals damage to this creature, that source's controller loses that much life unless they sacrifice that many permanents of their choice."),
    )
    .with_ability(Ability::madness("{3}{B}{B}"))
}
