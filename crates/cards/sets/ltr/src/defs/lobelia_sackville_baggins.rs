use crate::helpers::*;
use crate::ids::LOBELIA_SACKVILLE_BAGGINS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lobelia Sackville-Baggins: Flash
// Menace
// When Lobelia enters, exile target creature card from an opponent's graveyard that was put there from the battlefield this turn, then create X Treasure tokens, where X is the exiled card's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOBELIA_SACKVILLE_BAGGINS,
        "Lobelia Sackville-Baggins",
        "{2}{B}",
        &["Halfling", "Citizen"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flash, Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Creature)
                    .opponent_controls()
                    .put_into_graveyard_from_battlefield_this_turn(),
            )],
            Effect::seq(vec![
                // By ruling, its power as it last existed in the graveyard.
                Effect::call_amount(
                    "power",
                    Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::Power,
                    },
                ),
                Effect::exile(Objects::Target(0)),
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("ltr", token_ids::TREASURE),
                    Amount::named("power"),
                ),
            ]),
        )
        .with_text("When Lobelia enters, exile target creature card from an opponent's graveyard that was put there from the battlefield this turn, then create X Treasure tokens, where X is the exiled card's power."),
    )
}
