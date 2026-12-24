use crate::helpers::*;
use crate::ids::INVASION_OF_MERCADIA_KYREN_FLAMEWRIGHT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Haste};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;

// Invasion of Mercadia: (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's defeated, exile it, then cast it transformed.)
// When this Siege enters, you may discard a card. If you do, draw two cards.
// // Kyren Flamewright: {2}{R}, {T}, Discard a card: Create two 1/1 blue and red Elemental creature tokens. Creatures you control get +1/+0 and gain haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::battle(
        INVASION_OF_MERCADIA_KYREN_FLAMEWRIGHT,
        "Invasion of Mercadia",
        "{1}{R}",
        &["Siege"],
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Discard { count: 1 },
            then: Some(Box::new(Effect::draw(2))),
            otherwise: None,
        })
        .with_text("When this Siege enters, you may discard a card. If you do, draw two cards."),
    )
    .with_back_face(
        CardDefinition::creature(
            INVASION_OF_MERCADIA_KYREN_FLAMEWRIGHT,
            "Kyren Flamewright",
            "",
            &["Goblin", "Spellshaper"],
            3,
            3,
        )
        .with_color_indicator(&[Color::Red])
        .with_ability(
            Ability::activated(
                vec![mana("{2}{R}"), Cost::Tap, Cost::DiscardCard],
                vec![],
                // Rule 611.2c: the creatures are fixed as it resolves, the
                // new tokens included.
                Effect::seq(vec![
                    Effect::create_tokens(token("mom", token_ids::ELEMENTAL_1_1_BLUE_RED), 2),
                    Effect::Pump {
                        what: Objects::Matching(creatures_you_control()),
                        power: Amount::Fixed(1),
                        toughness: Amount::Fixed(0),
                    },
                    Effect::gain_keyword(Objects::Matching(creatures_you_control()), Haste),
                ]),
            )
            .with_text("{2}{R}, {T}, Discard a card: Create two 1/1 blue and red Elemental creature tokens. Creatures you control get +1/+0 and gain haste until end of turn."),
        ),
    )
}
