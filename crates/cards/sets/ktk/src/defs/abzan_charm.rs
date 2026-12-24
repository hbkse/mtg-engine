use crate::ids::ABZAN_CHARM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Abzan Charm: Choose one —
// • Exile target creature with power 3 or greater.
// • You draw two cards and you lose 2 life.
// • Distribute two +1/+1 counters among one or two target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ABZAN_CHARM, "Abzan Charm", "{W}{B}{G}").modal(vec![
        (
            vec![TargetSpec::object(ObjectFilter::creature().min_power(3))],
            Effect::exile(Objects::Target(0)),
        ),
        (
            vec![],
            Effect::seq(vec![
                Effect::draw(2),
                crate::helpers::lose(2, mtg_engine_core::effect::PlayerRef::Controller),
            ]),
        ),
        (
            vec![TargetSpec::creature().divided_among_at_most(2, 2)],
            Effect::PutCounters {
                on: Objects::EachTarget,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Listings,
            },
        ),
    ])
}
