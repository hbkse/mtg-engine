use crate::ids::SUMMON_BRYNHILDR;
use mtg_engine_core::ability::{Ability, Keyword, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, Condition, Effect, Objects, PlayTerms, PlayUntil, PlayerRef,
};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Summon: Brynhildr: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Chain — Exile the top card of your library. During any turn you put a lore counter on this Saga, you may play that card.
// II, III — Gestalt Mode — When you next cast a creature spell this turn, it gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::saga(SUMMON_BRYNHILDR, "Summon: Brynhildr", "{1}{R}")
        .also_type(CardType::Creature)
        .with_subtypes(&["Saga", "Knight"])
        .with_pt(2, 1)
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::seq(vec![
                    Effect::exile(Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(Amount::Fixed(1)),
                    }).named("exiled"),
                    // Rule 601.3: the permission applies only during a turn
                    // in which you put a lore counter on this Saga.
                    Effect::MayPlay {
                        what: Objects::named("exiled"),
                        choose: None,
                        until: PlayUntil::WhileExiled,
                        free: false,
                        cast_only: false,
                        terms: PlayTerms {
                            condition: Some(Condition::happened_this_turn(
                                EventFilter::new(EventKind::CountersPut)
                                    .with(EventPredicate::Object(ObjectFilter::attached_self()))
                                    .with(EventPredicate::Counter(CounterKind::lore()))
                                    .by(Who::You),
                            )),
                            ..Default::default()
                        },
                    },
                ]),
            )
            .with_text("I — Chain — Exile the top card of your library. During any turn you put a lore counter on this Saga, you may play that card."),
        )
        .with_ability(
            Ability::chapter(
                &[2, 3],
                vec![],
                Effect::Delayed {
                    at: DelayedAt::YouNextCast(ObjectFilter::spell().with_type(CardType::Creature)),
                    effect: Box::new(Effect::gain_keyword(Objects::Triggering, Keyword::Haste)),
                    targets: vec![],
                    this_turn: true,
                },
            )
            .with_text("II, III — Gestalt Mode — When you next cast a creature spell this turn, it gains haste until end of turn."),
        )
}
