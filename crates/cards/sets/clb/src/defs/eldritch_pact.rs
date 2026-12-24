use crate::helpers::*;
use crate::ids::ELDRITCH_PACT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Eldritch Pact: Target player draws X cards and loses X life, where X is the number of cards in their graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ELDRITCH_PACT, "Eldritch Pact", "{6}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            // One X for both (rule 608.2h).
            Effect::call_amount(
                "x",
                count(ObjectFilter::card_in_graveyard().controlled_by_target(0)),
            ),
            Effect::DrawCards {
                player: PlayerRef::Target(0),
                count: Amount::named("x"),
            },
            Effect::LoseLife {
                player: PlayerRef::Target(0),
                amount: Amount::named("x"),
            },
        ]),
    )
}
