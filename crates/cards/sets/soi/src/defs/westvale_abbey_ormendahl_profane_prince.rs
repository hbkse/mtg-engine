use crate::helpers::*;
use crate::ids::WESTVALE_ABBEY_ORMENDAHL_PROFANE_PRINCE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::{Color, ManaType};

// Westvale Abbey: {T}: Add {C}.
// {5}, {T}, Pay 1 life: Create a 1/1 white and black Human Cleric creature token.
// {5}, {T}, Sacrifice five creatures: Transform this land, then untap it.
// // Ormendahl, Profane Prince: Flying, lifelink, indestructible, haste
pub fn card() -> CardDefinition {
    CardDefinition::land(WESTVALE_ABBEY_ORMENDAHL_PROFANE_PRINCE, "Westvale Abbey")
        .with_ability(mana_ability(
            vec![Cost::Tap],
            Effect::add_mana(ManaType::Colorless),
        ))
        .with_ability(
            Ability::activated(
                vec![mana("{5}"), Cost::Tap, Cost::PayLife(1)],
                vec![],
                Effect::create_tokens(token("soi", token_ids::HUMAN_CLERIC_1_1_WHITE_BLACK), 1),
            )
            .with_text(
                "{5}, {T}, Pay 1 life: Create a 1/1 white and black Human Cleric creature token.",
            ),
        )
        .with_ability(
            Ability::activated(
                vec![
                    mana("{5}"),
                    Cost::Tap,
                    Cost::sacrifice_permanents(creatures_you_control(), 5, vec![]),
                ],
                vec![],
                Effect::seq(vec![
                    Effect::Transform(Objects::This),
                    Effect::Untap(Objects::This),
                ]),
            )
            .with_text("{5}, {T}, Sacrifice five creatures: Transform this land, then untap it."),
        )
        .with_back_face(
            CardDefinition::creature(
                WESTVALE_ABBEY_ORMENDAHL_PROFANE_PRINCE,
                "Ormendahl, Profane Prince",
                "",
                &["Demon"],
                9,
                7,
            )
            .legendary()
            .with_color_indicator(&[Color::Black])
            .with_keywords(&[
                Keyword::Flying,
                Keyword::Lifelink,
                Keyword::Indestructible,
                Keyword::Haste,
            ]),
        )
}
