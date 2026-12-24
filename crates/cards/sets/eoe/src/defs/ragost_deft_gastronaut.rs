use crate::helpers::*;
use crate::ids::RAGOST_DEFT_GASTRONAUT;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Ragost, Deft Gastronaut: Artifacts you control are Foods in addition to their other types and have "{2}, {T}, Sacrifice this artifact: You gain 3 life."
// {1}, {T}, Sacrifice a Food: Ragost deals 3 damage to each opponent.
// At the beginning of each end step, if you gained life this turn, untap Ragost.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAGOST_DEFT_GASTRONAUT,
        "Ragost, Deft Gastronaut",
        "{R}{W}",
        &["Lobster", "Citizen"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::permanent()
            .with_type(CardType::Artifact)
            .you_control(),
        changes: CharacteristicChanges {
            add_subtypes: vec!["Food".into()],
            add_abilities: vec![
                Ability::activated(
                    vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
                    vec![],
                    Effect::gain_life(3),
                )
                .with_text("{2}, {T}, Sacrifice this artifact: You gain 3 life."),
            ],
            ..Default::default()
        },
    }))
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::Tap,
                Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Food").you_control()),
            ],
            vec![],
            damage_each_opponent(3),
        )
        .with_text("{1}, {T}, Sacrifice a Food: Ragost deals 3 damage to each opponent."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::Any),
            gained_life_this_turn(),
            vec![],
            Effect::Untap(Objects::This),
        )
        .with_text(
            "At the beginning of each end step, if you gained life this turn, untap Ragost.",
        ),
    )
}
