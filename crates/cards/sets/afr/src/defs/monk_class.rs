use crate::helpers::*;
use crate::ids::MONK_CLASS;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayTerms, PlayUntil, PlayerRef};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Monk Class: (Gain the next level as a sorcery to add its ability.)
// The second spell you cast each turn costs {1} less to cast.
// {W}{U}: Level 2
// When this Class becomes level 2, return up to one target nonland permanent to its owner's hand.
// {1}{W}{U}: Level 3
// At the beginning of your upkeep, exile the top card of your library. For as long as it remains exiled, it has "You may cast this card from exile as long as you've cast another spell this turn."
pub fn card() -> CardDefinition {
    CardDefinition::class(MONK_CLASS, "Monk Class", "{W}{U}")
        .with_ability(Ability::Static(StaticAbility::CostReduction {
            spells: ObjectFilter::spell().nth_spell_this_turn(2),
            amount: 1,
            per: None,
        }))
        .class_level(
            2,
            "{W}{U}",
            vec![Ability::triggered(
                Trigger::this_class_becomes_level(2),
                vec![TargetSpec::object(nonland_permanent()).optional()],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("When this Class becomes level 2, return up to one target nonland permanent to its owner's hand.")],
        )
        .class_level(
            3,
            "{1}{W}{U}",
            vec![Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::You),
                vec![],
                Effect::seq(vec![
                    Effect::exile(Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(mtg_engine_core::effect::Amount::Fixed(1)),
                    }).named("exiled"),
                    Effect::MayPlay {
                        what: Objects::named("exiled"),
                        choose: None,
                        until: PlayUntil::WhileExiled,
                        free: false,
                        cast_only: true,
                        terms: PlayTerms {
                            condition: Some(Condition::Happened {
                                event: EventFilter::cast(Who::You, ObjectFilter::spell()),
                                window: Window::ThisTurn,
                            }),
                            ..Default::default()
                        },
                    },
                ]),
            )
            .with_text("At the beginning of your upkeep, exile the top card of your library. For as long as it remains exiled, it has \"You may cast this card from exile as long as you've cast another spell this turn.\"")],
        )
}
