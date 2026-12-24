use crate::helpers::*;
use crate::ids::TRIBUTE_TO_HOROBI_ECHO_OF_DEATHS_WAIL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Tribute to Horobi: (As this Saga enters and after your draw step, add a lore counter.)
// I, II — Each opponent creates a 1/1 black Rat Rogue creature token.
// III — Exile this Saga, then return it to the battlefield transformed under your control.
// // Echo of Death's Wail: Flying, haste
// When this creature enters, gain control of all Rat tokens.
// Whenever this creature attacks, you may sacrifice another creature. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::saga(
        TRIBUTE_TO_HOROBI_ECHO_OF_DEATHS_WAIL,
        "Tribute to Horobi",
        "{1}{B}",
    )
    .with_ability(
        Ability::chapter(
            &[1, 2],
            vec![],
            Effect::create_tokens_for(
                PlayerRef::EachOpponent,
                token("neo", token_ids::RAT_ROGUE),
                Amount::Fixed(1),
            ),
        )
        .with_text("I, II — Each opponent creates a 1/1 black Rat Rogue creature token."),
    )
    .with_ability(
        // Rule 712.11a: it returns with its back face up.
        Ability::chapter(
            &[3],
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::This).named("exiled"),
                Effect::PutOntoBattlefieldTransformed(Objects::named("exiled")),
            ]),
        )
        .with_text("III — Exile this Saga, then return it to the battlefield transformed under your control."),
    )
    .with_back_face(
        CardDefinition::creature(
            TRIBUTE_TO_HOROBI_ECHO_OF_DEATHS_WAIL,
            "Echo of Death's Wail",
            "",
            &["Spirit"],
            3,
            3,
        )
        .also_type(CardType::Enchantment)
        .with_color_indicator(&[Color::Black])
        .with_keywords(&[Keyword::Flying, Keyword::Haste])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::GainControl {
                    what: Objects::Matching(ObjectFilter::permanent().token(true).subtype("Rat")),
                    player: PlayerRef::Controller,
                    until_end_of_turn: false,
                },
            )
            .with_text("When this creature enters, gain control of all Rat tokens."),
        )
        .with_ability(
            Ability::when_attacks(Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::creature().you_control().other(),
                },
                then: Some(Box::new(Effect::draw(1))),
                otherwise: None,
            })
            .with_text("Whenever this creature attacks, you may sacrifice another creature. If you do, draw a card."),
        ),
    )
}
