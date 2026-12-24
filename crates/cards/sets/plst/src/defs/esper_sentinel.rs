use crate::helpers::*;
use crate::ids::ESPER_SENTINEL;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity, ResolutionCost};

// Esper Sentinel: Whenever an opponent casts their first noncreature spell each turn, draw a card unless that player pays {X}, where X is this creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ESPER_SENTINEL,
        "Esper Sentinel",
        "{W}",
        &["Human", "Soldier"],
        1,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::Opponent, noncreature_spell(), 1),
            vec![],
            unless_paid(
                PlayerRef::Triggering,
                // Rule 608.2h: its power as this resolves, or as it last was.
                ResolutionCost::ManaAmount {
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Power,
                    },
                },
                Effect::draw(1),
            ),
        )
        .with_text("Whenever an opponent casts their first noncreature spell each turn, draw a card unless that player pays {X}, where X is this creature's power."),
    )
}
