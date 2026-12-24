use crate::helpers::*;
use crate::ids::MU_YANLING_SKY_DANCER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Flying, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects, PlayerRef};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mu Yanling, Sky Dancer: +2: Until your next turn, up to one target creature gets -2/-0 and loses flying.
// −3: Create a 4/4 blue Elemental Bird creature token with flying.
// −8: You get an emblem with "Islands you control have '{T}: Draw a card.'"
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        MU_YANLING_SKY_DANCER,
        "Mu Yanling, Sky Dancer",
        "{1}{U}{U}",
        "Yanling",
        2,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            2,
            vec![TargetSpec::creature().optional()],
            Effect::UntilYourNextTurn(Box::new(Effect::seq(vec![
                Effect::pump(0, -2, 0),
                // Rule 613.1f: losing flying is layer 6.
                Effect::until_end_of_turn(
                    Objects::Target(0),
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        lose_keywords: vec![Flying],
                        ..Default::default()
                    }),
                ),
            ]))),
        )
        .with_text(
            "+2: Until your next turn, up to one target creature gets -2/-0 and loses flying.",
        ),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![],
            Effect::create_tokens(token("m20", token_ids::ELEMENTAL_BIRD), 1),
        )
        .with_text("−3: Create a 4/4 blue Elemental Bird creature token with flying."),
    )
    .with_ability(
        Ability::loyalty(
            -8,
            vec![],
            // Rule 114.1.
            Effect::CreateEmblem {
                player: PlayerRef::Controller,
                abilities: vec![Ability::Static(StaticAbility::GrantAbility {
                    filter: ObjectFilter::permanent().subtype("Island").you_control(),
                    ability: Box::new(
                        Ability::activated(vec![Cost::Tap], vec![], Effect::draw(1))
                            .with_text("{T}: Draw a card."),
                    ),
                })],
            },
        )
        .with_text("−8: You get an emblem with \"Islands you control have '{T}: Draw a card.'\""),
    )
}
