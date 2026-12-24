use crate::helpers::*;
use crate::ids::NIGHTMARES_AND_DAYDREAMS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Nightmares and Daydreams: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
// I, II, III — Until your next turn, whenever you cast an instant or sorcery spell, target player mills cards equal to that spell's mana value.
// IV — Draw a card. If a graveyard has twenty or more cards in it, draw three cards instead.
pub fn card() -> CardDefinition {
    CardDefinition::saga(
        NIGHTMARES_AND_DAYDREAMS,
        "Nightmares and Daydreams",
        "{2}{U}",
    )
    .with_ability(
        Ability::chapter(
            &[1, 2, 3],
            vec![],
            // Rule 603.7b: a delayed trigger lasting until your next turn.
            Effect::delayed_targeting(
                DelayedAt::WheneverUntilYourNextTurn(Box::new(you_cast_instant_or_sorcery())),
                vec![TargetSpec::player()],
                Effect::Mill {
                    player: PlayerRef::Target(0),
                    count: that_spells_mana_value(),
                },
            ),
        )
        .with_text("I, II, III — Until your next turn, whenever you cast an instant or sorcery spell, target player mills cards equal to that spell's mana value."),
    )
    .with_ability(
        Ability::chapter(
            &[4],
            vec![],
            Effect::if_else(
                // Rule 404.1: each player has their own graveyard.
                Condition::ForAnyPlayer {
                    players: PlayerRef::EachPlayer,
                    condition: Box::new(Condition::AmountAtLeast {
                        amount: count(
                            ObjectFilter::card_in_graveyard()
                                .owned_by(ControllerFilter::ThatPlayer),
                        ),
                        n: 20,
                    }),
                },
                Effect::draw(3),
                Effect::draw(1),
            ),
        )
        .with_text("IV — Draw a card. If a graveyard has twenty or more cards in it, draw three cards instead."),
    )
}
