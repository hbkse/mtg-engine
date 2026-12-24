use crate::helpers::*;
use crate::ids::THE_LEGEND_OF_ROKU_AVATAR_ROKU;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, Objects, PlayUntil};

// The Legend of Roku: (As this Saga enters and after your draw step, add a lore counter.)
// I — Exile the top three cards of your library. Until the end of your next turn, you may play those cards.
// II — Add one mana of any color.
// III — Exile this Saga, then return it to the battlefield transformed under your control.
// // Avatar Roku: Firebending 4 (Whenever this creature attacks, add {R}{R}{R}{R}. This mana lasts until end of combat.)
// {8}: Create a 4/4 red Dragon creature token with flying and firebending 4.
pub fn card() -> CardDefinition {
    CardDefinition::saga(
        THE_LEGEND_OF_ROKU_AVATAR_ROKU,
        "The Legend of Roku",
        "{2}{R}{R}",
    )
    .with_ability(
        Ability::chapter(&[1], vec![], may_play_top(3, None, PlayUntil::EndOfYourNextTurn))
            .with_text("I — Exile the top three cards of your library. Until the end of your next turn, you may play those cards."),
    )
    .with_ability(
        Ability::chapter(
            &[2],
            vec![],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
        )
        .with_text("II — Add one mana of any color."),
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
            THE_LEGEND_OF_ROKU_AVATAR_ROKU,
            "Avatar Roku",
            "",
            &["Avatar"],
            4,
            4,
        )
        .legendary()
        .with_ability(Ability::firebending(4))
        .with_ability(
            Ability::activated(
                vec![mana("{8}")],
                vec![],
                Effect::create_tokens(
                    token("tla", token_ids::DRAGON_4_4_RED_FLYING_FIREBENDING_4),
                    1,
                ),
            )
            .with_text("{8}: Create a 4/4 red Dragon creature token with flying and firebending 4."),
        ),
    )
}
