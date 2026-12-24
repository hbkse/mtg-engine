use crate::helpers::*;
use crate::ids::MOUTH_FEED;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
// Mouth // Feed
// Mouth ({2}{G}, Sorcery): Create a 3/3 green Hippo creature token.
// Feed ({3}{G}, Sorcery): Aftermath (Cast this spell only from your graveyard. Then exile it.) Draw a card for each creature you control with power 3 or greater.
pub fn card() -> CardDefinition {
    let id = MOUTH_FEED;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::sorcery(id.clone(), "Mouth", "{2}{G}").spell(
            vec![],
            Effect::create_tokens(token("akh", token_ids::HIPPO), 1),
        ),
        CardDefinition::sorcery(id, "Feed", "{3}{G}")
            .with_ability(Ability::aftermath())
            .spell(
                vec![],
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: count(creatures_you_control().min_power(3)),
                },
            ),
    )
}
