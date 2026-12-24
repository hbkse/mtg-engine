use crate::helpers::*;
use crate::ids::FABLE_OF_THE_MIRROR_BREAKER_REFLECTION_OF_KIKI_JIKI;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, CopyExceptions, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fable of the Mirror-Breaker: (As this Saga enters and after your draw step, add a lore counter.)
// I — Create a 2/2 red Goblin Shaman creature token with "Whenever this token attacks, create a Treasure token."
// II — You may discard up to two cards. If you do, draw that many cards.
// III — Exile this Saga, then return it to the battlefield transformed under your control.
// // Reflection of Kiki-Jiki: {1}, {T}: Create a token that's a copy of another target nonlegendary creature you control, except it has haste. Sacrifice it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::saga(
        FABLE_OF_THE_MIRROR_BREAKER_REFLECTION_OF_KIKI_JIKI,
        "Fable of the Mirror-Breaker",
        "{2}{R}",
    )
    .with_ability(
        Ability::chapter(
            &[1],
            vec![],
            Effect::create_tokens(token("neo", token_ids::GOBLIN_SHAMAN), 1),
        )
        .with_text("I — Create a 2/2 red Goblin Shaman creature token with \"Whenever this token attacks, create a Treasure token.\""),
    )
    .with_ability(
        Ability::chapter(
            &[2],
            vec![],
            Effect::seq(vec![
                Effect::DiscardAnyNumber {
                    player: PlayerRef::Controller,
                    max: Some(Amount::Fixed(2)),
                }.named("discarded"),
                // "That many": the number discarded (608.2c).
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::named("discarded"),
                },
            ]),
        )
        .with_text("II — You may discard up to two cards. If you do, draw that many cards."),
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
            FABLE_OF_THE_MIRROR_BREAKER_REFLECTION_OF_KIKI_JIKI,
            "Reflection of Kiki-Jiki",
            "",
            &["Goblin", "Shaman"],
            2,
            2,
        )
        .also_type(CardType::Enchantment)
        .with_color_indicator(&[Color::Red])
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::creature()
                        .you_control()
                        .other()
                        .not_supertype(Supertype::Legendary),
                )],
                Effect::seq(vec![
                    token_copy(
                        Objects::Target(0),
                        CopyExceptions {
                            add_abilities: vec![Ability::Keyword(Keyword::Haste)],
                            ..Default::default()
                        },
                    ).named("created"),
                    at_next_end_step(Effect::sacrifice(Objects::named("created"))),
                ]),
            )
            .with_text("{1}, {T}: Create a token that's a copy of another target nonlegendary creature you control, except it has haste. Sacrifice it at the beginning of the next end step."),
        ),
    )
}
