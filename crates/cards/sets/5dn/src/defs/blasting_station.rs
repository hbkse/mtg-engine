use crate::ids::BLASTING_STATION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Blasting Station: {T}, Sacrifice a creature: This artifact deals 1 damage to any target.
// Whenever a creature enters, you may untap this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BLASTING_STATION, "Blasting Station", "{3}")
        .with_ability(
            Ability::activated(
                vec![
                    Cost::Tap,
                    Cost::SacrificeMatching(ObjectFilter::creature().you_control()),
                ],
                vec![TargetSpec::any_target()],
                Effect::damage(1, 0),
            )
            .with_text("{T}, Sacrifice a creature: This artifact deals 1 damage to any target."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::enters(ObjectFilter::creature()),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::Untap(Objects::This)),
                },
            )
            .with_text("Whenever a creature enters, you may untap this artifact."),
        )
}
