use crate::helpers::*;
use crate::ids::THREE_BOWLS_OF_PORRIDGE;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, SpellMode};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Three Bowls of Porridge: {2}, {T}: Choose one that hasn't been chosen —
// • This artifact deals 2 damage to target creature.
// • Tap target creature.
// • Sacrifice this artifact. You gain 3 life.
pub fn card() -> CardDefinition {
    let target_creature = || vec![TargetSpec::object(ObjectFilter::creature())];
    CardDefinition::artifact(THREE_BOWLS_OF_PORRIDGE, "Three Bowls of Porridge", "{2}")
        .with_subtypes(&["Food"])
        .with_ability(
            // Rules 700.2 / 700.2a: the mode is chosen as it's activated,
            // never one chosen for this object before.
            Ability::Activated(ActivatedAbility {
                modes: vec![
                    SpellMode::new(
                        target_creature(),
                        Effect::DealDamage {
                            from: Objects::This,
                            to: DamageTo::Target(0),
                            amount: Amount::Fixed(2),
                        },
                    ),
                    SpellMode::new(target_creature(), Effect::Tap(Objects::Target(0))),
                    SpellMode::new(
                        vec![],
                        Effect::seq(vec![
                            Effect::sacrifice(Objects::This),
                            Effect::GainLife {
                                player: PlayerRef::Controller,
                                amount: Amount::Fixed(3),
                            },
                        ]),
                    ),
                ],
                ..ActivatedAbility::new(vec![mana("{2}"), Cost::Tap], vec![], Effect::seq(vec![]))
            })
            .modes_once()
            .with_text("{2}, {T}: Choose one that hasn't been chosen —"),
        )
}
