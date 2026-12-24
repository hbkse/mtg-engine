use crate::helpers::*;
use crate::ids::EXPLODING_BARREL;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Exploding Barrel: {T}: Add one mana of any color. Put a pressure counter on this artifact.
// {8}, {T}, Sacrifice this artifact: It deals 20 damage to target creature. This ability costs {1} less to activate for each pressure counter on this artifact. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(EXPLODING_BARREL, "Exploding Barrel", "{3}")
        .with_ability(mana_ability(
            vec![Cost::Tap],
            Effect::seq(vec![
                Effect::produce(ManaProduce::Choice {
                    options: all_colors(),
                    count: 1,
                }),
                put_counters(Objects::This, named("pressure"), 1),
            ]),
        ))
        .with_ability(
            Ability::Activated(ActivatedAbility {
                sorcery_speed: true,
                costs_less: Some(Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Counters(named("pressure")),
                }),
                ..ActivatedAbility::new(
                    vec![mana("{8}"), Cost::Tap, Cost::SacrificeThis],
                    vec![TargetSpec::creature()],
                    Effect::damage(20, 0),
                )
            })
            .with_text("{8}, {T}, Sacrifice this artifact: It deals 20 damage to target creature. This ability costs {1} less to activate for each pressure counter on this artifact. Activate only as a sorcery."),
        )
}
