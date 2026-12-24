use crate::ids::THE_PARTING_OF_THE_WAYS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Parting of the Ways: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Exile the top five cards of your library. For each nonland card exiled this way, put a number of time counters on that card equal to its mana value. If it doesn't have suspend, it gains suspend.
// II — Time travel, then time travel.
// III — For each opponent, destroy up to one target artifact that player controls.
pub fn card() -> CardDefinition {
    CardDefinition::saga(THE_PARTING_OF_THE_WAYS, "The Parting of the Ways", "{4}{R}{R}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::seq(vec![
                    Effect::exile(Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(Amount::Fixed(5)),
                    })
                    .named("exiled"),
                    Effect::ForEachObject {
                        what: Objects::Matching(
                            ObjectFilter::card_in_exile()
                                .not_type(CardType::Land)
                                .among(Objects::named("exiled")),
                        ),
                        effect: Box::new(Effect::seq(vec![
                            Effect::PutCounters {
                                on: Objects::Affected,
                                counter: CounterKind::time(),
                                count: Amount::Quantity {
                                    of: Objects::Affected,
                                    what: Quantity::ManaValue,
                                },
                            },
                            Effect::gain_suspend(Objects::Affected),
                        ])),
                    },
                ]),
            )
            .with_text("I — Exile the top five cards of your library. For each nonland card exiled this way, put a number of time counters on that card equal to its mana value. If it doesn't have suspend, it gains suspend."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                Effect::seq(vec![Effect::time_travel(), Effect::time_travel()]),
            )
            .with_text("II — Time travel, then time travel."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .opponent_controls(),
                )
                .one_per_controller()],
                Effect::Destroy(Objects::EachTarget),
            )
            .with_text("III — For each opponent, destroy up to one target artifact that player controls."),
        )
}
