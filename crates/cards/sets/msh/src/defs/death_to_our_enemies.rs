use crate::helpers::*;
use crate::ids::DEATH_TO_OUR_ENEMIES;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Death to Our Enemies: Whenever you cast a noncreature spell, create a tapped Treasure token and put a plan counter on this enchantment.
// When the fourth plan counter is put on this enchantment, sacrifice it. When you do, it deals 7 damage divided as you choose among one or two targets.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DEATH_TO_OUR_ENEMIES, "Death to Our Enemies", "{2}{R}")
        .with_subtypes(&["Plan"])
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, noncreature_spell()),
                vec![],
                Effect::seq(vec![
                    Effect::CreateTokens {
                        player: PlayerRef::Controller,
                        token: Box::new(token("msh", token_ids::TREASURE)),
                        count: Amount::Fixed(1),
                        tapped: true,
                        counters: vec![],
                        attached_to: None,
                    },
                    put_counters(Objects::This, named("plan"), 1),
                ]),
            )
            .with_text("Whenever you cast a noncreature spell, create a tapped Treasure token and put a plan counter on this enchantment."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::nth_counter_put(ObjectFilter::attached_self(), named("plan"), 4),
                vec![],
                Effect::seq(vec![
                    Effect::sacrifice(Objects::This),
                    // Rule 603.12: a reflexive trigger, its targets chosen
                    // as it goes on the stack; 601.2d: the division too.
                    Effect::when(
                        Condition::YouSacrificedThisWay,
                        Effect::ReflexiveTrigger {
                            targets: vec![TargetSpec::any_target().divided_among_at_most(7, 2)],
                            effect: Box::new(Effect::DealDamage {
                                from: Objects::This,
                                to: DamageTo::EachTarget,
                                amount: Amount::Listings,
                            }),
                        },
                    ),
                ]),
            )
            .with_text("When the fourth plan counter is put on this enchantment, sacrifice it. When you do, it deals 7 damage divided as you choose among one or two targets."),
        )
}
