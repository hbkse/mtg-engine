use crate::helpers::*;
use crate::ids::HORNET_NEST;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Defender, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Hornet Nest: Defender (This creature can't attack.)
// Whenever this creature is dealt damage, create that many 1/1 green Insect creature tokens with flying and deathtouch. (Any amount of damage a creature with deathtouch deals to a creature is enough to destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(HORNET_NEST, "Hornet Nest", "{2}{G}", &["Insect"], 0, 2)
        .with_keywords(&[Defender])
        .with_ability(
            Ability::triggered(
                Trigger::dealt_damage(ObjectFilter::attached_self()),
                vec![],
                Effect::CreateTokens {
                    player: PlayerRef::Controller,
                    token: Box::new(token("m15", token_ids::INSECT_1_1_GREEN_FLYING_DEATHTOUCH)),
                    count: Amount::EventAmount,
                    tapped: false,
                    counters: vec![],
                    attached_to: None,
                },
            )
            .with_text("Whenever this creature is dealt damage, create that many 1/1 green Insect creature tokens with flying and deathtouch."),
        )
}
