use crate::helpers::*;
use crate::ids::NECROGEN_CENSER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Necrogen Censer: This artifact enters with two charge counters on it.
// {T}, Remove a charge counter from this artifact: Target player loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(NECROGEN_CENSER, "Necrogen Censer", "{3}")
        // Rule 614.1c.
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: named("charge"),
            count: Amount::Fixed(2),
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
                vec![TargetSpec::player()],
                lose(2, PlayerRef::Target(0)),
            )
            .with_text(
                "{T}, Remove a charge counter from this artifact: Target player loses 2 life.",
            ),
        )
}
