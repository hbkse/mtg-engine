use crate::helpers::*;
use crate::ids::LOOT_THE_KEY_TO_EVERYTHING;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayUntil, PlayerRef};

// Loot, the Key to Everything: Ward {1}
// At the beginning of your upkeep, exile the top X cards of your library, where X is the number of card types among other nonland permanents you control. You may play those cards this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOOT_THE_KEY_TO_EVERYTHING,
        "Loot, the Key to Everything",
        "{G}{U}{R}",
        &["Beast", "Noble"],
        1,
        2,
    )
    .legendary()
    .with_ability(Ability::ward("{1}", 0))
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Aggregate {
                        over: Objects::Matching(nonland_permanent().you_control().other()),
                        what: Aggregate::DistinctCardTypes,
                    }),
                }).named("exiled"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: false,
                    cast_only: false,
                    terms: Default::default(),
                },
            ]),
        )
        .with_text("At the beginning of your upkeep, exile the top X cards of your library, where X is the number of card types among other nonland permanents you control. You may play those cards this turn."),
    )
}
