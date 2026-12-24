use crate::helpers::*;
use crate::ids::DOOM_REIGNS_SUPREME;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Doom Reigns Supreme: Whenever a Villain you control enters, each opponent loses 1 life and you gain 1 life. Put a plan counter on this enchantment.
// When the fifth plan counter is put on this enchantment, sacrifice it. When you do, target opponent exiles the top five cards of their library. You may cast up to two spells from among the exiled cards without paying their mana costs.
pub fn card() -> CardDefinition {
    let plan = || CounterKind::Named("plan".into());
    CardDefinition::enchantment(DOOM_REIGNS_SUPREME, "Doom Reigns Supreme", "{1}{B}")
        .with_subtypes(&["Plan"])
        .with_ability(
            Ability::triggered(
                Trigger::enters(ObjectFilter::permanent().you_control().subtype("Villain")),
                vec![],
                Effect::seq(vec![
                    drain_that_much(1),
                    Effect::PutCounters {
                        on: Objects::This,
                        counter: plan(),
                        count: Amount::Fixed(1),
                    },
                ]),
            )
            .with_text("Whenever a Villain you control enters, each opponent loses 1 life and you gain 1 life. Put a plan counter on this enchantment."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::nth_counter_put(ObjectFilter::attached_self(), plan(), 5),
                vec![],
                Effect::seq(vec![
                    Effect::sacrifice(Objects::This),
                    Effect::when(
                        Condition::YouSacrificedThisWay,
                        Effect::ReflexiveTrigger {
                            targets: vec![TargetSpec::opponent()],
                            effect: Box::new(Effect::seq(vec![
                                Effect::exile(Objects::TopOfLibrary {
                                    of: PlayerRef::Target(0),
                                    count: Box::new(Amount::Fixed(5)),
                                }).named("exiled"),
                                // Rule 608.2g: cast while this resolves.
                                Effect::CastAnyNumber {
                                    what: Objects::named("exiled"),
                                    free: true,
                                    play_lands: false,
                                    spells: None,
                                    max_total_mana_value: None,
                                    exiled_instead_of_graveyard: false,
                                    max: Some(2),
                                },
                            ])),
                        },
                    ),
                ]),
            )
            .with_text("When the fifth plan counter is put on this enchantment, sacrifice it. When you do, target opponent exiles the top five cards of their library. You may cast up to two spells from among the exiled cards without paying their mana costs."),
        )
}
