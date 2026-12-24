use crate::helpers::*;
use crate::ids::WOLVERINE_BEST_THERE_IS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Wolverine, Best There Is: Unrivaled Lethality — Double all damage Wolverine would deal.
// At the beginning of each end step, if Wolverine dealt damage to another creature this turn, put a +1/+1 counter on him.
// {1}{G}: Regenerate Wolverine. (The next time he would be destroyed this turn, instead tap him, remove him from combat, and heal all damage on him.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(WOLVERINE_BEST_THERE_IS, "Wolverine, Best There Is", "{1}{R}{G}", &["Mutant", "Berserker", "Hero"], 2, 2)
        .legendary()
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::DamageDealt {
                source: ObjectFilter::attached_self(),
                opponents_only: false,
                to_player: None,
                combat: None,
                to: None,
            },
            instead: Instead::Double,
        }))
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::End, Who::Any),
                Condition::Happened {
                    event: EventFilter::new(EventKind::DamageDealt)
                        .source(ObjectFilter::attached_self())
                        .object(ObjectFilter::creature().other()),
                    window: Window::ThisTurn,
                },
                vec![],
                plus_counter(Objects::This),
            )
            .with_text("At the beginning of each end step, if Wolverine dealt damage to another creature this turn, put a +1/+1 counter on him."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}{G}")],
                vec![],
                Effect::regenerate(Objects::This),
            )
            .with_text("{1}{G}: Regenerate Wolverine."),
        )
}
