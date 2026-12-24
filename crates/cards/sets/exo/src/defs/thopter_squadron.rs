use crate::helpers::*;
use crate::ids::THOPTER_SQUADRON;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Thopter Squadron: Flying
// This creature enters with three +1/+1 counters on it.
// {1}, Remove a +1/+1 counter from this creature: Create a 1/1 colorless Thopter artifact creature token with flying. Activate only as a sorcery.
// {1}, Sacrifice another Thopter: Put a +1/+1 counter on this creature. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THOPTER_SQUADRON,
        "Thopter Squadron",
        "{5}",
        &["Thopter"],
        0,
        0,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(3),
        condition: None,
    }))
    .with_ability(
        Ability::activated_sorcery(
            vec![
                mana("{1}"),
                Cost::RemoveCounters {
                    counter: CounterKind::PlusOnePlusOne,
                    count: 1,
                },
            ],
            vec![],
            Effect::create_tokens(token("m15", token_ids::THOPTER_1_1_COLORLESS), 1),
        )
        .with_text("{1}, Remove a +1/+1 counter from this creature: Create a 1/1 colorless Thopter artifact creature token with flying. Activate only as a sorcery."),
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![
                mana("{1}"),
                Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Thopter").other()),
            ],
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("{1}, Sacrifice another Thopter: Put a +1/+1 counter on this creature. Activate only as a sorcery."),
    )
}
