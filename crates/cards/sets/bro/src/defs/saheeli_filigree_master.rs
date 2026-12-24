use crate::helpers::*;
use crate::ids::SAHEELI_FILIGREE_MASTER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Saheeli, Filigree Master: +1: Scry 1. You may tap an untapped artifact you control. If you do, draw a card.
// −2: Create two 1/1 colorless Thopter artifact creature tokens with flying. They gain haste until end of turn.
// −4: You get an emblem with "Artifact creatures you control get +1/+1" and "Artifact spells you cast cost {1} less to cast."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        SAHEELI_FILIGREE_MASTER,
        "Saheeli, Filigree Master",
        "{2}{U}{R}",
        "Saheeli",
        3,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::seq(vec![
                Effect::scry(1),
                Effect::if_you_tap(
                    ObjectFilter::permanent().with_type(CardType::Artifact),
                    1,
                    Effect::draw(1),
                ),
            ]),
        )
        .with_text("+1: Scry 1. You may tap an untapped artifact you control. If you do, draw a card."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("bro", token_ids::THOPTER_1_1_COLORLESS), 2).named("created"),
                Effect::gain_keyword(Objects::named("created"), Keyword::Haste),
            ]),
        )
        .with_text("−2: Create two 1/1 colorless Thopter artifact creature tokens with flying. They gain haste until end of turn."),
    )
    .with_ability(
        Ability::loyalty(
            -4,
            vec![],
            Effect::CreateEmblem {
                player: PlayerRef::Controller,
                abilities: vec![
                    Ability::Static(StaticAbility::ModifyPowerToughness {
                        filter: creatures_you_control()
                            .with(Predicate::Type(vec![CardType::Artifact])),
                        power: Amount::Fixed(1),
                        toughness: Amount::Fixed(1),
                    }),
                    Ability::Static(StaticAbility::CostReduction {
                        spells: ObjectFilter::spell().with_type(CardType::Artifact),
                        amount: 1,
                        per: None,
                    }),
                ],
            },
        )
        .with_text("−4: You get an emblem with \"Artifact creatures you control get +1/+1\" and \"Artifact spells you cast cost {1} less to cast.\""),
    )
}
