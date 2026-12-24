use crate::helpers::*;
use crate::ids::STAFF_OF_COMPLEATION;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Staff of Compleation: {T}, Pay 1 life: Destroy target permanent you own.
// {T}, Pay 2 life: Add one mana of any color.
// {T}, Pay 3 life: Proliferate.
// {T}, Pay 4 life: Draw a card.
// {5}: Untap this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(STAFF_OF_COMPLEATION, "Staff of Compleation", "{3}")
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::PayLife(1)],
                vec![TargetSpec::object(ObjectFilter::permanent().you_own())],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("{T}, Pay 1 life: Destroy target permanent you own."),
        )
        .with_ability(Ability::Activated(ActivatedAbility {
            mana_ability: true,
            ..ActivatedAbility::new(
                vec![Cost::Tap, Cost::PayLife(2)],
                vec![],
                Effect::produce(ManaProduce::Choice {
                    options: ANY_COLOR.to_vec(),
                    count: 1,
                }),
            )
        }))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::PayLife(3)],
                vec![],
                Effect::Proliferate,
            )
            .with_text("{T}, Pay 3 life: Proliferate."),
        )
        .with_ability(
            Ability::activated(vec![Cost::Tap, Cost::PayLife(4)], vec![], Effect::draw(1))
                .with_text("{T}, Pay 4 life: Draw a card."),
        )
        .with_ability(
            Ability::activated(vec![mana("{5}")], vec![], Effect::Untap(Objects::This))
                .with_text("{5}: Untap this artifact."),
        )
}
