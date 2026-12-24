use crate::helpers::*;
use crate::ids::PARNESSE_THE_SUBTLE_BRUSH;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Parnesse, the Subtle Brush: Whenever you or a permanent you control becomes the target of a spell or ability an opponent controls, counter that spell or ability unless that player pays 4 life.
// Whenever you copy a spell, up to one target opponent may also copy that spell. They may choose new targets for that copy.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PARNESSE_THE_SUBTLE_BRUSH, "Parnesse, the Subtle Brush", "{2}{U}{B}{R}", &["Vampire", "Wizard"], 4, 4)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::targeted(ObjectFilter::permanent().you_control(), Who::Opponent),
                    Trigger::On(
                        EventFilter::new(EventKind::Targeted)
                            .with(EventPredicate::TargetPlayer(Who::You))
                            .by(Who::Opponent),
                    ),
                ]),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Triggering,
                    cost: ResolutionCost::Life { amount: Amount::Fixed(4) },
                    then: None,
                    otherwise: Some(Box::new(Effect::counter(Objects::Triggering))),
                },
            )
            .with_text("Whenever you or a permanent you control becomes the target of a spell or ability an opponent controls, counter that spell or ability unless that player pays 4 life."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::On(EventFilter::new(EventKind::SpellCopied).by(Who::You)),
                vec![TargetSpec::opponent().optional()],
                // "That spell" is the one copied, as it last existed on the
                // stack if it has left it (608.2h).
                Effect::ChosenBy {
                    chooser: PlayerRef::Target(0),
                    effect: Box::new(Effect::Optional {
                        effect: Box::new(Effect::CopySpellBy {
                            spell: Objects::TriggeringOther,
                            copier: PlayerRef::Target(0),
                        }),
                    }),
                },
            )
            .with_text("Whenever you copy a spell, up to one target opponent may also copy that spell. They may choose new targets for that copy."),
        )
}
