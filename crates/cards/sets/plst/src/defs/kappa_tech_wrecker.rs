use crate::helpers::*;
use crate::ids::KAPPA_TECH_WRECKER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kappa Tech-Wrecker: Ninjutsu {1}{G}
// This creature enters with a deathtouch counter on it.
// Whenever this creature deals combat damage to a player, you may remove a deathtouch counter from it. When you do, exile target artifact or enchantment that player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KAPPA_TECH_WRECKER,
        "Kappa Tech-Wrecker",
        "{1}{G}",
        &["Turtle", "Ninja"],
        1,
        3,
    )
    .with_ability(Ability::ninjutsu("{1}{G}"))
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: named("deathtouch"),
        count: Amount::Fixed(1),
        condition: None,
    }))
    .with_ability(
        // Rule 603.12: the reflexive ability is still about the damaged
        // player, so it can target only what that player controls.
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                Effect::Optional {
                    effect: Box::new(Effect::RemoveCounters {
                        from: Objects::This,
                        counter: CounterKind::Named("deathtouch".into()),
                        count: Amount::Fixed(1),
                    }),
                }.named("counters"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("counters"),
                        n: 1,
                    },
                    Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::object(
                            artifact_or_enchantment().triggering_player_controls(),
                        )],
                        effect: Box::new(Effect::exile(Objects::Target(0))),
                    },
                ),
            ]),
        )
        .with_text("Whenever this creature deals combat damage to a player, you may remove a deathtouch counter from it. When you do, exile target artifact or enchantment that player controls."),
    )
}
