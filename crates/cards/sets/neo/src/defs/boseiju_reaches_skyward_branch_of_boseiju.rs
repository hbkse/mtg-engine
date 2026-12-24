use crate::helpers::*;
use crate::ids::BOSEIJU_REACHES_SKYWARD_BRANCH_OF_BOSEIJU;
use mtg_engine_core::ability::{Ability, Keyword::Reach, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::{CardDestination, Effect, LibraryPosition, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Boseiju Reaches Skyward: (As this Saga enters and after your draw step, add a lore counter.)
// I — Search your library for up to two basic Forest cards, reveal them, put them into your hand, then shuffle.
// II — Put up to one target land card from your graveyard on top of your library.
// III — Exile this Saga, then return it to the battlefield transformed under your control.
// // Branch of Boseiju: Reach
// This creature gets +1/+1 for each land you control.
pub fn card() -> CardDefinition {
    let lands = || {
        count(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        )
    };
    CardDefinition::saga(
        BOSEIJU_REACHES_SKYWARD_BRANCH_OF_BOSEIJU,
        "Boseiju Reaches Skyward",
        "{3}{G}",
    )
    .with_ability(
        Ability::chapter(
            &[1],
            vec![],
            Effect::search_library(
                ObjectFilter::basic_land_card_in_library().subtype("Forest"),
                2,
                CardDestination::Hand,
            ),
        )
        .with_text("I — Search your library for up to two basic Forest cards, reveal them, put them into your hand, then shuffle."),
    )
    .with_ability(
        Ability::chapter(
            &[2],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Land),
            )
            .optional()],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Top,
            },
        )
        .with_text("II — Put up to one target land card from your graveyard on top of your library."),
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
            BOSEIJU_REACHES_SKYWARD_BRANCH_OF_BOSEIJU,
            "Branch of Boseiju",
            "",
            &["Plant"],
            0,
            0,
        )
        .also_type(CardType::Enchantment)
        .with_color_indicator(&[Color::Green])
        .with_keywords(&[Reach])
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: lands(),
            toughness: lands(),
        })),
    )
}
