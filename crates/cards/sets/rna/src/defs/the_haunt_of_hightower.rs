use crate::helpers::*;
use crate::ids::THE_HAUNT_OF_HIGHTOWER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// The Haunt of Hightower: Flying, lifelink
// Whenever The Haunt of Hightower attacks, defending player discards a card.
// Whenever a card is put into an opponent's graveyard from anywhere, put a +1/+1 counter on The Haunt of Hightower.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_HAUNT_OF_HIGHTOWER,
        "The Haunt of Hightower",
        "{4}{B}{B}",
        &["Vampire"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Lifelink])
    .with_ability(
        Ability::when_attacks(discard_for(1, PlayerRef::DefendingPlayer))
            .with_text("Whenever The Haunt of Hightower attacks, defending player discards a card."),
    )
    .with_ability(
        Ability::triggered(
            // Rule 404.2: a card goes to its owner's graveyard; a token isn't a card.
            Trigger::put_into_graveyard_from(
                ObjectFilter::card_in_graveyard()
                    .owned_by(ControllerFilter::Opponent)
                    .token(false),
                FilterZone::Any,
            ),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever a card is put into an opponent's graveyard from anywhere, put a +1/+1 counter on The Haunt of Hightower."),
    )
}
