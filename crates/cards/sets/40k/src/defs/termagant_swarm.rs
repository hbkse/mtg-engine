use crate::helpers::*;
use crate::ids::TERMAGANT_SWARM;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};

// Termagant Swarm: Ravenous (This creature enters with X +1/+1 counters on it. If X is 5 or more, draw a card when it enters.)
// Death Frenzy — When this creature dies, create a number of 1/1 green Tyranid creature tokens equal to this creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TERMAGANT_SWARM,
        "Termagant Swarm",
        "{X}{G}",
        &["Tyranid"],
        0,
        0,
    )
    .ravenous()
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("40k", token_ids::TYRANID_1_1_GREEN),
                Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
            ),
        )
        .with_text("Death Frenzy — When this creature dies, create a number of 1/1 green Tyranid creature tokens equal to this creature's power."),
    )
}
