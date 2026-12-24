use crate::helpers::*;
use crate::ids::LEATHERHEAD_SWAMP_STALKER;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Leatherhead, Swamp Stalker: Trample
// Leatherhead enters with a hexproof counter on her.
// Whenever Leatherhead deals combat damage to a player, you may remove a counter from her. When you do, destroy target artifact or enchantment that player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEATHERHEAD_SWAMP_STALKER,
        "Leatherhead, Swamp Stalker",
        "{2}{G}{G}",
        &["Crocodile", "Mutant", "Rogue"],
        5,
        4,
    )
    .legendary()
    .with_keywords(&[Trample])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: named("hexproof"),
        count: Amount::Fixed(1),
        condition: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::RemoveCountersOfAnyKind {
                        from: Objects::This,
                        count: Amount::Fixed(1),
                    }.named("counters"),
                    // Rule 603.12: only if a counter was removed; "that
                    // player" is the one the parent triggered on.
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("counters"),
                            n: 1,
                        },
                        Effect::ReflexiveTrigger {
                            targets: vec![TargetSpec::object(
                                artifact_or_enchantment().triggering_player_controls(),
                            )],
                            effect: Box::new(Effect::Destroy(Objects::Target(0))),
                        },
                    ),
                ])),
            },
        )
        .with_text("Whenever Leatherhead deals combat damage to a player, you may remove a counter from her. When you do, destroy target artifact or enchantment that player controls."),
    )
}
