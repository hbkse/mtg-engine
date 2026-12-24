use crate::helpers::*;
use crate::ids::LIVING_ARTIFACT;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Living Artifact: Enchant artifact
// Whenever you're dealt damage, put that many vitality counters on this Aura.
// At the beginning of your upkeep, you may remove a vitality counter from this Aura. If you do, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        LIVING_ARTIFACT,
        "Living Artifact",
        "{G}",
        ObjectFilter::permanent().with_type(CardType::Artifact),
    )
    .with_ability(
        Ability::triggered(
            Trigger::player_dealt_damage(Who::You, None),
            vec![],
            Effect::PutCounters {
                on: Objects::This,
                counter: named("vitality"),
                count: Amount::EventAmount,
            },
        )
        .with_text("Whenever you're dealt damage, put that many vitality counters on this Aura."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            // With no vitality counter there's nothing to remove, so the
            // life can't be gained.
            Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::RemoveCounters {
                            from: Objects::This,
                            counter: named("vitality"),
                            count: Amount::Fixed(1),
                        },
                        Effect::gain_life(1),
                    ])),
                },
        )
        .with_text("At the beginning of your upkeep, you may remove a vitality counter from this Aura. If you do, you gain 1 life."),
    )
}
