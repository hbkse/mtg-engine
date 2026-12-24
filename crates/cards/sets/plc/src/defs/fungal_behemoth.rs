use crate::helpers::*;
use crate::ids::FUNGAL_BEHEMOTH;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fungal Behemoth: Fungal Behemoth's power and toughness are each equal to the number of +1/+1 counters on creatures you control.
// Suspend X—{X}{G}{G}. X can't be 0. (Rather than cast this card from your hand, you may pay {X}{G}{G} and exile it with X time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost. It has haste.)
// Whenever a time counter is removed from this card while it's exiled, you may put a +1/+1 counter on target creature.
pub fn card() -> CardDefinition {
    let counters = || Amount::Aggregate {
        over: Objects::Matching(creatures_you_control()),
        what: Aggregate::TotalCounters(CounterKind::PlusOnePlusOne),
    };
    CardDefinition::creature(FUNGAL_BEHEMOTH, "Fungal Behemoth", "{3}{G}", &["Fungus"], 0, 0)
        .star_pt(true, true)
        // Rule 604.3: a characteristic-defining ability, in every zone.
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: counters(),
                toughness: counters(),
            },
        ))
        .suspend_x("{X}{G}{G}")
        .with_ability(
            Ability::triggered_in_exile(
                Trigger::a_counter_removed(ObjectFilter::card_in_exile().this(), CounterKind::time()),
                None,
                vec![TargetSpec::creature()],
                Effect::Optional {
                    effect: Box::new(plus_one_counter_on(Objects::Target(0))),
                },
            )
            .with_text("Whenever a time counter is removed from this card while it's exiled, you may put a +1/+1 counter on target creature."),
        )
}
