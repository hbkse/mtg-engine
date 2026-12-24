use crate::helpers::*;
use crate::ids::CHASM_SKULKER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;

// Chasm Skulker: Whenever you draw a card, put a +1/+1 counter on this creature.
// When this creature dies, create X 1/1 blue Squid creature tokens with islandwalk, where X is the number of +1/+1 counters on this creature. (They can't be blocked as long as defending player controls an Island.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHASM_SKULKER,
        "Chasm Skulker",
        "{2}{U}",
        &["Squid", "Horror"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, None),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever you draw a card, put a +1/+1 counter on this creature."),
    )
    // Its counters as it last existed on the battlefield (rule 603.10a).
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("m15", token_ids::SQUID)),
                count: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::Counters(CounterKind::PlusOnePlusOne),
                },
                tapped: false,
                counters: vec![],
                attached_to: None,
            },
        )
        .with_text("When this creature dies, create X 1/1 blue Squid creature tokens with islandwalk, where X is the number of +1/+1 counters on this creature."),
    )
}
