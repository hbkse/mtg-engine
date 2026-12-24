use crate::helpers::*;
use crate::ids::GRAVE_ENDEAVOR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;

// Grave Endeavor: Roll two d10 and choose one result. Return a creature card from your graveyard to the battlefield with a number of +1/+1 counters on it equal to that result. Then each opponent loses X life and you gain X life, where X is the other result.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GRAVE_ENDEAVOR, "Grave Endeavor", "{5}{B}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::roll_and_choose(2, 10, "that result", "the other result"),
            // Not a target: chosen now (rule 608.2d).
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: creature_card_in_your_graveyard(),
                count: Amount::Fixed(1),
                add_to_chosen: false,
                per_type: false,
                up_to: false,
                together: vec![],
            }
            .named("creature card"),
            Effect::put_onto_battlefield(Objects::named("creature card"))
                .with_entry_counters(CounterKind::PlusOnePlusOne, Amount::named("that result")),
            Effect::LoseLife {
                player: PlayerRef::EachOpponent,
                amount: Amount::named("the other result"),
            },
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::named("the other result"),
            },
        ]),
    )
}
