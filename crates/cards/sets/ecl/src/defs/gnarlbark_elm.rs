use crate::helpers::*;
use crate::ids::GNARLBARK_ELM;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gnarlbark Elm: This creature enters with two -1/-1 counters on it.
// {2}{B}, Remove two counters from this creature: Target creature gets -2/-2 until end of turn. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GNARLBARK_ELM,
        "Gnarlbark Elm",
        "{2}{B}",
        &["Treefolk", "Warlock"],
        3,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::MinusOneMinusOne,
        count: Amount::Fixed(2),
        condition: None,
    }))
    .with_ability(
        Ability::activated_sorcery(
            vec![
                mana("{2}{B}"),
                Cost::remove_counters_from(ObjectFilter::attached_self(), None, 2),
            ],
            vec![TargetSpec::creature()],
            Effect::pump(0, -2, -2),
        )
        .with_text("{2}{B}, Remove two counters from this creature: Target creature gets -2/-2 until end of turn. Activate only as a sorcery."),
    )
}
