use crate::helpers::*;
use crate::ids::OBELISK_SPIDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Obelisk Spider: Reach
// Whenever this creature deals combat damage to a creature, put a -1/-1 counter on that creature.
// Whenever you put one or more -1/-1 counters on a creature, each opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(OBELISK_SPIDER, "Obelisk Spider", "{1}{B}{G}", &["Spider"], 1, 4).with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                Some(true),
                DamageRecipient::Creature,
            ),
            vec![],
            put_counters(Objects::Triggering, CounterKind::MinusOneMinusOne, 1),
        )
        .with_text("Whenever this creature deals combat damage to a creature, put a -1/-1 counter on that creature."),
    ).with_ability(
        Ability::triggered(
            Trigger::counters_put(ObjectFilter::creature(), CounterKind::MinusOneMinusOne, Who::You),
            vec![],
            drain(1),
        )
        .with_text("Whenever you put one or more -1/-1 counters on a creature, each opponent loses 1 life and you gain 1 life."),
    )
}
