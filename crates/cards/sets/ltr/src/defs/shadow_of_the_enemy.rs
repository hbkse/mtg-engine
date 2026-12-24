use crate::ids::SHADOW_OF_THE_ENEMY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayTerms, PlayUntil};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Shadow of the Enemy: Exile all creature cards from target player's graveyard. You may cast spells from among those cards for as long as they remain exiled, and mana of any type can be spent to cast them.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SHADOW_OF_THE_ENEMY, "Shadow of the Enemy", "{3}{B}{B}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::exile(Objects::Matching(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Creature)
                    .owned_by(ControllerFilter::TargetPlayer(0)),
            ))
            .named("exiled"),
            Effect::MayPlay {
                what: Objects::named("exiled"),
                choose: None,
                until: PlayUntil::WhileExiled,
                free: false,
                cast_only: true,
                terms: PlayTerms {
                    any_mana: true,
                    ..Default::default()
                },
            },
        ]),
    )
}
