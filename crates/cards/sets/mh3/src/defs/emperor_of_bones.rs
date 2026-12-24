use crate::helpers::*;
use crate::ids::EMPEROR_OF_BONES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Emperor of Bones: At the beginning of combat on your turn, exile up to one target card from a graveyard.
// {1}{B}: Adapt 2. (If this creature has no +1/+1 counters on it, put two +1/+1 counters on it.)
// Whenever one or more +1/+1 counters are put on this creature, put a creature card exiled with this creature onto the battlefield under your control with a finality counter on it. It gains haste. Sacrifice it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EMPEROR_OF_BONES, "Emperor of Bones", "{1}{B}", &["Skeleton", "Noble"], 2, 2)
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard()).optional()],
                // Rule 607.2a: linked to the last ability.
                Effect::ExileWithSource(Objects::Target(0)),
            )
            .with_text("At the beginning of combat on your turn, exile up to one target card from a graveyard."),
        )
        .with_ability(
            Ability::activated(vec![mana("{1}{B}")], vec![], Effect::adapt(2))
                .with_text("{1}{B}: Adapt 2."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::counters_put(
                    ObjectFilter::attached_self(),
                    CounterKind::PlusOnePlusOne,
                    Who::Any,
                ),
                vec![],
                Effect::seq(vec![
                    Effect::choose_objects(
                        PlayerRef::Controller,
                        ObjectFilter::card_in_exile()
                            .with_type(CardType::Creature)
                            .exiled_with_source(),
                        1,
                    )
                    .named("chosen"),
                    Effect::PutOntoBattlefield {
                        what: Objects::named("chosen"),
                        owner_controls: false,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![(CounterKind::finality(), Amount::Fixed(1))],
                    }
                    .named("entered"),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("entered"),
                            n: 1,
                        },
                        Effect::seq(vec![
                            gains_keyword_indefinitely(Objects::named("entered"), Keyword::Haste),
                            at_next_end_step(Effect::sacrifice(Objects::named("entered"))),
                        ]),
                    ),
                ]),
            )
            .with_text("Whenever one or more +1/+1 counters are put on this creature, put a creature card exiled with this creature onto the battlefield under your control with a finality counter on it. It gains haste. Sacrifice it at the beginning of the next end step."),
        )
}
