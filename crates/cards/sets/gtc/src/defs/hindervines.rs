use crate::ids::HINDERVINES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Hindervines: Prevent all combat damage that would be dealt this turn by creatures with no +1/+1 counters on them.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HINDERVINES, "Hindervines", "{2}{G}").spell(
        vec![],
        // Rules 615.9 / 611.2c: judged as each creature would deal the
        // damage, creatures that arrive later included.
        DamageShield {
            any_recipient: true,
            ..DamageShield::to(DamageTo::Several(vec![]))
        }
        .combat()
        .from_sources(
            ObjectFilter::creature()
                .except(ObjectFilter::creature().with_counter(CounterKind::PlusOnePlusOne)),
        )
        .effect(),
    )
}
