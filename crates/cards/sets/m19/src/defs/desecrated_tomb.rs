use crate::helpers::*;
use crate::ids::DESECRATED_TOMB;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Desecrated Tomb: Whenever one or more creature cards leave your graveyard, create a 1/1 black Bat creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DESECRATED_TOMB, "Desecrated Tomb", "{3}").with_ability(
        // Rule 603.2c: once for creature cards that leave at the same time.
        Ability::triggered(
            Trigger::OneOrMore(
                card_leaves_your_graveyard().object(
                    ObjectFilter::in_zone(FilterZone::Any)
                        .you_own()
                        .with_type(CardType::Creature),
                ),
            ),
            vec![],
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("m19", token_ids::BAT_1_1_BLACK)),
                count: Amount::Fixed(1),
                tapped: false,
                counters: vec![],
                attached_to: None,
            },
        )
        .with_text("Whenever one or more creature cards leave your graveyard, create a 1/1 black Bat creature token with flying."),
    )
}
