use crate::helpers::*;
use crate::ids::RAGAVAN_NIMBLE_PILFERER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayUntil, PlayerRef};

// Ragavan, Nimble Pilferer: Whenever Ragavan deals combat damage to a player, create a Treasure token and exile the top card of that player's library. Until end of turn, you may cast that card.
// Dash {1}{R} (You may cast this spell for its dash cost. If you do, it gains haste, and it's returned from the battlefield to its owner's hand at the beginning of the next end step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAGAVAN_NIMBLE_PILFERER,
        "Ragavan, Nimble Pilferer",
        "{R}",
        &["Monkey", "Pirate"],
        2,
        1,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("mh2", token_ids::TREASURE), 1),
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Triggering,
                    count: Box::new(Amount::Fixed(1)),
                })
                .named("exiled"),
                // "Cast", not "play": a land stays exiled (ruling).
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: false,
                    cast_only: true,
                    terms: Default::default(),
                },
            ]),
        )
        .with_text("Whenever Ragavan deals combat damage to a player, create a Treasure token and exile the top card of that player's library. Until end of turn, you may cast that card."),
    )
    .dash("{1}{R}")
}
