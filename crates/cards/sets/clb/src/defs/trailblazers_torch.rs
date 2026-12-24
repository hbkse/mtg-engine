use crate::ids::TRAILBLAZERS_TORCH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Trailblazer's Torch: When this Equipment enters, you take the initiative.
// Whenever equipped creature becomes blocked, it deals 2 damage to each creature blocking it.
// Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(TRAILBLAZERS_TORCH, "Trailblazer's Torch", "{4}", "{1}")
        .with_ability(
            Ability::when_enters(Effect::take_the_initiative())
                .with_text("When this Equipment enters, you take the initiative."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::BecomesBlocked {
                    what: ObjectFilter::attached(),
                    each_creature: false,
                    by: None,
                },
                vec![],
                Effect::DealDamage {
                    from: Objects::Triggering,
                    to: DamageTo::Each(ObjectFilter::creature().blocking(
                        ObjectFilter::creature().with(Predicate::Is(Objects::Triggering)),
                    )),
                    amount: Amount::Fixed(2),
                },
            )
            .with_text("Whenever equipped creature becomes blocked, it deals 2 damage to each creature blocking it."),
        )
}
