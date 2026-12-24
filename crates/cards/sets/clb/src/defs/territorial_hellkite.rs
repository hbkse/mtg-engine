use crate::helpers::*;
use crate::ids::TERRITORIAL_HELLKITE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Territorial Hellkite: Flying, haste
// At the beginning of combat on your turn, choose an opponent at random that this creature didn't attack during your last combat. This creature attacks that player this combat if able. If you can't choose an opponent this way, tap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TERRITORIAL_HELLKITE,
        "Territorial Hellkite",
        "{2}{R}{R}",
        &["Dragon"],
        6,
        5,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            // With two players, the only opponent is chosen unless this
            // creature attacked them (not a planeswalker, 508.1b).
            Effect::if_else(
                Condition::Happened {
                    event: EventFilter::new(EventKind::Attacked)
                        .object(ObjectFilter::attached_self())
                        .with(EventPredicate::ObjectAttackedPlayer(PlayerRef::EachOpponent)),
                    window: Window::YourLastCombat,
                },
                Effect::Tap(Objects::This),
                // Rule 508.1d.
                Effect::UntilEndOfCombat(Box::new(Effect::restrict(
                    Objects::This,
                    Restriction::AttacksPlayerIfAble(Who::Opponent),
                ))),
            ),
        )
        .with_text("At the beginning of combat on your turn, choose an opponent at random that this creature didn't attack during your last combat. This creature attacks that player this combat if able. If you can't choose an opponent this way, tap this creature."),
    )
}
