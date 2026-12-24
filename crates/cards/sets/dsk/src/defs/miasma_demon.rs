use crate::ids::MIASMA_DEMON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Miasma Demon: Flying
// When this creature enters, you may discard any number of cards. When you do, up to that many target creatures each get -2/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MIASMA_DEMON, "Miasma Demon", "{4}{B}{B}", &["Demon"], 5, 4)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::seq(vec![
                    // "You may discard any number": none is the choice not
                    // to.
                    Effect::DiscardAnyNumber {
                        player: PlayerRef::Controller,
                        max: None,
                    }.named("discarded"),
                    // Rule 603.12: "when you do" (at least one discarded),
                    // up to that many targets.
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("discarded"),
                            n: 1,
                        },
                        Effect::ReflexiveTrigger {
                            targets: vec![TargetSpec::creature().up_to(Amount::named("discarded"))],
                            effect: Box::new(Effect::Pump {
                                what: Objects::EachTarget,
                                power: Amount::Fixed(-2),
                                toughness: Amount::Fixed(-2),
                            }),
                        },
                    ),
                ]),
            )
            .with_text("When this creature enters, you may discard any number of cards. When you do, up to that many target creatures each get -2/-2 until end of turn."),
        )
}
