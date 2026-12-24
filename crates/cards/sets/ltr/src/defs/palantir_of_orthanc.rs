use crate::helpers::*;
use crate::ids::PALANTIR_OF_ORTHANC;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::TargetSpec;

// Palantír of Orthanc: At the beginning of your end step, put an influence counter on Palantír of Orthanc and scry 2. Then target opponent may have you draw a card. If that player doesn't, you mill X cards, where X is the number of influence counters on Palantír of Orthanc, and that player loses life equal to the total mana value of those cards.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PALANTIR_OF_ORTHANC, "Palantír of Orthanc", "{3}")
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![TargetSpec::opponent()],
                Effect::seq(vec![
                    put_counters(Objects::This, named("influence"), 1),
                    Effect::scry(2),
                    Effect::ChosenBy {
                        chooser: PlayerRef::Target(0),
                        effect: Box::new(Effect::ChoiceOf(vec![
                            Effect::draw(1),
                            Effect::seq(vec![
                                Effect::Mill {
                                    player: PlayerRef::Controller,
                                    count: Amount::Quantity {
                                        of: Objects::This,
                                        what: Quantity::Counters(named("influence")),
                                    },
                                }
                                .named("milled"),
                                Effect::LoseLife {
                                    player: PlayerRef::Target(0),
                                    amount: Amount::Aggregate {
                                        over: Objects::named("milled"),
                                        what: Aggregate::TotalManaValue,
                                    },
                                },
                            ]),
                        ])),
                    },
                ]),
            )
            .with_text("At the beginning of your end step, put an influence counter on Palantír of Orthanc and scry 2. Then target opponent may have you draw a card. If that player doesn't, you mill X cards, where X is the number of influence counters on Palantír of Orthanc, and that player loses life equal to the total mana value of those cards."),
        )
}
