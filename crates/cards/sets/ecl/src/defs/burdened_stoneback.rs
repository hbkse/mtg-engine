use crate::helpers::*;
use crate::ids::BURDENED_STONEBACK;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Burdened Stoneback: This creature enters with two -1/-1 counters on it.
// {1}{W}, Remove a counter from this creature: Target creature gains indestructible until end of turn. Activate only as a sorcery. (Damage and effects that say "destroy" don't destroy it. If its toughness is 0 or less, it still dies.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BURDENED_STONEBACK,
        "Burdened Stoneback",
        "{1}{W}",
        &["Giant", "Warrior"],
        4,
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
                mana("{1}{W}"),
                Cost::remove_counters_from(ObjectFilter::attached_self(), None, 1),
            ],
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
        )
        .with_text("{1}{W}, Remove a counter from this creature: Target creature gains indestructible until end of turn. Activate only as a sorcery."),
    )
}
