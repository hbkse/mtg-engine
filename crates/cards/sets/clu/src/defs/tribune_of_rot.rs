use crate::helpers::*;
use crate::ids::TRIBUNE_OF_ROT;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Tribune of Rot: Whenever this creature attacks, mill two cards. For each creature card milled this way, create a 1/1 green Saproling creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TRIBUNE_OF_ROT, "Tribune of Rot", "{1}{B/G}{B/G}", &["Elf", "Shaman"], 3, 3)
        .with_ability(
            Ability::when_attacks(Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(2),
                }
                .named("milled"),
                Effect::CreateTokens {
                    player: PlayerRef::Controller,
                    token: Box::new(token("clu", token_ids::SAPROLING)),
                    count: count(
                        ObjectFilter::in_zone(FilterZone::Any)
                            .with_type(CardType::Creature)
                            .among(Objects::named("milled")),
                    ),
                    tapped: false,
                    counters: vec![],
                    attached_to: None,
                },
            ]))
            .with_text("Whenever this creature attacks, mill two cards. For each creature card milled this way, create a 1/1 green Saproling creature token."),
        )
}
