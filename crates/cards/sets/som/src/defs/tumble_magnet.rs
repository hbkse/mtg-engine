use crate::helpers::*;
use crate::ids::TUMBLE_MAGNET;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Tumble Magnet: This artifact enters with three charge counters on it.
// {T}, Remove a charge counter from this artifact: Tap target artifact or creature.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TUMBLE_MAGNET, "Tumble Magnet", "{3}")
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: named("charge"),
            count: Amount::Fixed(3),
            condition: None,
        }))
        .with_ability(
            Ability::activated(
                vec![
                    Cost::Tap,
                    Cost::RemoveCounters {
                        counter: named("charge"),
                        count: 1,
                    },
                ],
                vec![TargetSpec::object(ObjectFilter::permanent().any_of(vec![
                    ObjectFilter::permanent().with_type(CardType::Artifact),
                    ObjectFilter::creature(),
                ]))],
                Effect::Tap(Objects::Target(0)),
            )
            .with_text(
                "{T}, Remove a charge counter from this artifact: Tap target artifact or creature.",
            ),
        )
}
