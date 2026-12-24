use crate::helpers::*;
use crate::ids::THE_LEGEND_OF_KURUK_AVATAR_KURUK;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// The Legend of Kuruk: (As this Saga enters and after your draw step, add a lore counter.)
// I, II — Scry 2, then draw a card.
// III — Exile this Saga, then return it to the battlefield transformed under your control.
// // Avatar Kuruk: Whenever you cast a spell, create a 1/1 colorless Spirit creature token with "This token can't block or be blocked by non-Spirit creatures."
// Exhaust — Waterbend {20}: Take an extra turn after this one. (While paying a waterbend cost, you can tap your artifacts and creatures to help. Each one pays for {1}. Activate each exhaust ability only once.)
pub fn card() -> CardDefinition {
    CardDefinition::saga(
        THE_LEGEND_OF_KURUK_AVATAR_KURUK,
        "The Legend of Kuruk",
        "{2}{U}{U}",
    )
    .with_ability(
        Ability::chapter(
            &[1, 2],
            vec![],
            Effect::seq(vec![Effect::scry(2), Effect::draw(1)]),
        )
        .with_text("I, II — Scry 2, then draw a card."),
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
            THE_LEGEND_OF_KURUK_AVATAR_KURUK,
            "Avatar Kuruk",
            "",
            &["Avatar"],
            4,
            3,
        )
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, ObjectFilter::spell()),
                vec![],
                Effect::create_tokens(token("tla", token_ids::SPIRIT_1_1_COLORLESS_THIS_TOKEN_CANT_BLOCK), 1),
            )
            .with_text("Whenever you cast a spell, create a 1/1 colorless Spirit creature token with \"This token can't block or be blocked by non-Spirit creatures.\""),
        )
        .with_ability(
            Ability::exhaust(
                vec![Cost::waterbend("{20}")],
                vec![],
                Effect::ExtraTurn {
rules: vec![],
                    player: PlayerRef::Controller,
                },
                false,
            )
            .with_text("Exhaust — Waterbend {20}: Take an extra turn after this one."),
        ),
    )
}
