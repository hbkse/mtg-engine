use crate::helpers::*;
use crate::ids::ORIGIN_OF_BLACK_WIDOW;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Origin of Black Widow: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Each opponent sacrifices a creature of their choice.
// II — Creatures you control gain deathtouch until end of turn.
// III — Each opponent loses 1 life for each creature card in their graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::saga(ORIGIN_OF_BLACK_WIDOW, "Origin of Black Widow", "{2}{B}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::PlayerSacrifices {
                    player: PlayerRef::EachOpponent,
                    filter: ObjectFilter::creature(),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("I — Each opponent sacrifices a creature of their choice."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                Effect::gain_keyword(
                    Objects::Matching(creatures_you_control()),
                    Keyword::Deathtouch,
                ),
            )
            .with_text("II — Creatures you control gain deathtouch until end of turn."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::LoseLife {
                    player: PlayerRef::EachOpponent,
                    amount: count(
                        ObjectFilter::card_in_graveyard()
                            .with_type(CardType::Creature)
                            .owned_by(ControllerFilter::Opponent),
                    ),
                },
            )
            .with_text(
                "III — Each opponent loses 1 life for each creature card in their graveyard.",
            ),
        )
}
