use crate::helpers::token;
use crate::ids::GENESIS_OF_THE_DALEKS;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{EventRole, ObjectFilter, TargetSpec};

// Genesis of the Daleks: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
// I, II, III — Create a 3/3 black Dalek artifact creature token with menace for each lore counter on Genesis of the Daleks.
// IV — Target opponent faces a villainous choice — Destroy all Dalek creatures and each of your opponents loses life equal to the total power of Daleks that died this turn, or destroy all non-Dalek creatures.
pub fn card() -> CardDefinition {
    let daleks = || ObjectFilter::creature().subtype("Dalek");
    CardDefinition::saga(GENESIS_OF_THE_DALEKS, "Genesis of the Daleks", "{4}{B}{B}")
        .with_ability(
            Ability::chapter(
                &[1, 2, 3],
                vec![],
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("who", token_ids::DALEK),
                    Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(CounterKind::lore()),
                    },
                ),
            )
            .with_text("I, II, III — Create a 3/3 black Dalek artifact creature token with menace for each lore counter on Genesis of the Daleks."),
        )
        .with_ability(
            Ability::chapter(
                &[4],
                vec![TargetSpec::opponent()],
                Effect::faces_villainous_choice(
                    PlayerRef::Target(0),
                    [
                        (
                            "Destroy all Dalek creatures and each of your opponents loses life equal to the total power of Daleks that died this turn",
                            Effect::seq(vec![
                                Effect::Destroy(Objects::Matching(daleks())),
                                Effect::LoseLife {
                                    player: PlayerRef::EachOpponent,
                                    // Rule 608.2h: each Dalek's power as it
                                    // last existed on the battlefield.
                                    amount: Amount::Aggregate {
                                        over: Objects::InEvents {
                                            event: Box::new(EventFilter::dies(
                                                ObjectFilter::permanent().subtype("Dalek"),
                                            )),
                                            window: Window::ThisTurn,
                                            role: EventRole::Object,
                                        },
                                        what: Aggregate::TotalPowerAsLastExisted,
                                    },
                                },
                            ]),
                        ),
                        (
                            "Destroy all non-Dalek creatures",
                            Effect::Destroy(Objects::Matching(
                                ObjectFilter::creature().not_subtype("Dalek"),
                            )),
                        ),
                    ],
                ),
            )
            .with_text("IV — Target opponent faces a villainous choice — Destroy all Dalek creatures and each of your opponents loses life equal to the total power of Daleks that died this turn, or destroy all non-Dalek creatures."),
        )
}
