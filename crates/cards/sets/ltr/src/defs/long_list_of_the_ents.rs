use crate::ids::LONG_LIST_OF_THE_ENTS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Long List of the Ents: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after VI.)
// I, II, III, IV, V, VI — Note a creature type that hasn't been noted for this Saga. When you next cast a creature spell of that type this turn, that creature enters with an additional +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::saga(LONG_LIST_OF_THE_ENTS, "Long List of the Ents", "{G}").with_ability(
        Ability::chapter(
            &[1, 2, 3, 4, 5, 6],
            vec![],
            Effect::seq(vec![
                Effect::NoteCreatureType { chosen: false },
                // Rule 603.7a: a delayed triggered ability.
                Effect::Delayed {
                    at: DelayedAt::YouNextCast(
                        ObjectFilter::spell()
                            .with_type(CardType::Creature)
                            .chosen_type(),
                    ),
                    effect: Box::new(Effect::gain_ability(
                        Objects::Triggering,
                        Ability::Static(StaticAbility::EntersWithCounters {
                            filter: ObjectFilter::attached_self(),
                            counter: CounterKind::PlusOnePlusOne,
                            count: Amount::Fixed(1),
                            condition: None,
                        }),
                    )),
                    targets: vec![],
                    this_turn: true,
                },
            ]),
        )
        .with_text("I, II, III, IV, V, VI — Note a creature type that hasn't been noted for this Saga. When you next cast a creature spell of that type this turn, that creature enters with an additional +1/+1 counter on it."),
    )
}
