use crate::helpers::*;
use crate::ids::WILDGROWTH_ARCHAIC;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Wildgrowth Archaic: Reach, trample
// Converge — This creature enters with a +1/+1 counter on it for each color of mana spent to cast it.
// Whenever you cast a creature spell, that creature enters with X additional +1/+1 counters on it, where X is the number of colors of mana spent to cast it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WILDGROWTH_ARCHAIC, "Wildgrowth Archaic", "{2/G}{2/G}", &["Avatar"], 0, 0)
        .with_keywords(&[Reach, Trample])
        .with_ability(converge_counters())
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, ObjectFilter::spell().with_type(Creature)),
                vec![],
                // The spell gets the replacement effect (rules 614.1c,
                // 400.7a: effects on a permanent spell apply to the
                // permanent), counting as it enters the colors spent to
                // cast it.
                Effect::gain_ability(
                    Objects::Triggering,
                    Ability::Static(StaticAbility::EntersWithCounters {
                        filter: ObjectFilter::attached_self(),
                        counter: CounterKind::PlusOnePlusOne,
                        count: colors_spent(),
                        condition: None,
                    }),
                ),
            )
            .with_text("Whenever you cast a creature spell, that creature enters with X additional +1/+1 counters on it, where X is the number of colors of mana spent to cast it."),
        )
}
