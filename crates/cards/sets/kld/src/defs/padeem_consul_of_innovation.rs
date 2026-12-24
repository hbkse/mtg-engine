use crate::helpers::*;
use crate::ids::PADEEM_CONSUL_OF_INNOVATION;
use mtg_engine_core::ability::{Ability, Keyword::Hexproof, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Padeem, Consul of Innovation: Artifacts you control have hexproof. (They can't be the targets of spells or abilities your opponents control.)
// At the beginning of your upkeep, if you control the artifact with the greatest mana value or tied for the greatest mana value, draw a card.
pub fn card() -> CardDefinition {
    let artifacts = || ObjectFilter::permanent().with_type(CardType::Artifact);
    let greatest = |filter: ObjectFilter| Amount::Aggregate {
        over: Objects::Matching(filter),
        what: Aggregate::GreatestManaValue,
    };
    // Rule 202.3: an artifact you control has the greatest mana value
    // among all artifacts (ties included): you control one, and the
    // greatest among yours is at least the greatest among all.
    let greatest_is_yours = Condition::All(vec![
        control_at_least(artifacts().you_control(), 1),
        Condition::AmountAtLeast {
            amount: Amount::Minus(
                Box::new(greatest(artifacts().you_control())),
                Box::new(greatest(artifacts())),
            ),
            n: 0,
        },
    ]);
    CardDefinition::creature(
        PADEEM_CONSUL_OF_INNOVATION,
        "Padeem, Consul of Innovation",
        "{3}{U}",
        &["Vedalken", "Artificer"],
        1,
        4,
    )
    .legendary()
    .with_ability(Ability::grant(artifacts().you_control(), Hexproof))
    // Rule 603.4: an intervening "if", checked as it triggers and again as
    // it resolves.
    .with_ability(
        Ability::triggered_if(
            Trigger::your_upkeep(),
            greatest_is_yours,
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::Fixed(1),
            },
        )
        .with_text("At the beginning of your upkeep, if you control the artifact with the greatest mana value or tied for the greatest mana value, draw a card."),
    )
}
