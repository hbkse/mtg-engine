use crate::helpers::*;
use crate::ids::BROODGUARD_ELITE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Broodguard Elite: This creature enters with X +1/+1 counters on it.
// When this creature leaves the battlefield, put its counters on target creature you control.
// Warp {X}{G} (You may cast this card from your hand for its warp cost. Exile this creature at the beginning of the next end step, then you may cast it from exile on a later turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BROODGUARD_ELITE,
        "Broodguard Elite",
        "{X}{G}{G}",
        &["Insect", "Knight"],
        0,
        0,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::X,
        condition: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_leaves(),
            vec![TargetSpec::object(creatures_you_control())],
            Effect::PutItsCounters {
                from: Objects::This,
                on: Objects::Target(0),
            },
        )
        .with_text(
            "When this creature leaves the battlefield, put its counters on target creature you control.",
        ),
    )
    .with_ability(Ability::warp("{X}{G}"))
}
