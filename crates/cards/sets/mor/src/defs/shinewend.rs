use crate::helpers::*;
use crate::ids::SHINEWEND;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shinewend: Flying
// This creature enters with a +1/+1 counter on it.
// {1}{W}, Remove a +1/+1 counter from this creature: Destroy target enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHINEWEND, "Shinewend", "{1}{W}", &["Elemental"], 0, 0)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
            condition: None,
        }))
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}{W}"),
                    Cost::remove_counters_from(
                        ObjectFilter::attached_self(),
                        CounterKind::PlusOnePlusOne,
                        1,
                    ),
                ],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Enchantment),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text(
                "{1}{W}, Remove a +1/+1 counter from this creature: Destroy target enchantment.",
            ),
        )
}
