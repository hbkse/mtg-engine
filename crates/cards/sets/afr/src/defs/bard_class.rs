use crate::helpers::*;
use crate::ids::BARD_CLASS;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Bard Class: (Gain the next level as a sorcery to add its ability.)
// Legendary creatures you control enter with an additional +1/+1 counter on them.
// {R}{G}: Level 2
// Legendary spells you cast cost {R}{G} less to cast. This effect reduces only the amount of colored mana you pay.
// {3}{R}{G}: Level 3
// Whenever you cast a legendary spell, exile the top two cards of your library. You may play them this turn.
pub fn card() -> CardDefinition {
    CardDefinition::class(BARD_CLASS, "Bard Class", "{R}{G}")
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: creatures_you_control().supertype(Supertype::Legendary),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
            condition: None,
        }))
        .class_level(
            2,
            "{R}{G}",
            vec![Ability::Static(
                StaticAbility::cost_reduction_mana(ObjectFilter::spell().supertype(Supertype::Legendary), "{R}{G}")
                    .reducing_only_colored_mana(),
            )],
        )
        .class_level(
            3,
            "{3}{R}{G}",
            vec![Ability::triggered(
                Trigger::casts(Who::You, ObjectFilter::spell().supertype(Supertype::Legendary)),
                vec![],
                Effect::seq(vec![
                    Effect::exile(Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(Amount::Fixed(2)),
                    })
                    .named("exiled"),
                    Effect::MayPlay {
                        what: Objects::named("exiled"),
                        choose: None,
                        until: PlayUntil::EndOfTurn,
                        free: false,
                        cast_only: false,
                        terms: PlayTerms::default(),
                    },
                ]),
            )
            .with_text("Whenever you cast a legendary spell, exile the top two cards of your library. You may play them this turn.")],
        )
}
