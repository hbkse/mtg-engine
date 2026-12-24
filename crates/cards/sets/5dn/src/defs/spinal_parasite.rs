use crate::ids::SPINAL_PARASITE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Spinal Parasite: Sunburst (This creature enters with a +1/+1 counter on it for each color of mana spent to cast it.)
// Remove two +1/+1 counters from this creature: Remove a counter from target permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPINAL_PARASITE,
        "Spinal Parasite",
        "{5}",
        &["Insect"],
        -1,
        -1,
    )
    .also_type(CardType::Artifact)
    .sunburst()
    .with_ability(
        Ability::activated(
            vec![Cost::RemoveCounters {
                counter: CounterKind::PlusOnePlusOne,
                count: 2,
            }],
            vec![TargetSpec::permanent()],
            Effect::RemoveCountersOfAnyKind {
                from: Objects::Target(0),
                count: Amount::Fixed(1),
            },
        )
        .with_text(
            "Remove two +1/+1 counters from this creature: Remove a counter from target permanent.",
        ),
    )
}
