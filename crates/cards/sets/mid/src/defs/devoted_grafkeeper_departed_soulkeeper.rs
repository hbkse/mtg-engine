use crate::helpers::*;
use crate::ids::DEVOTED_GRAFKEEPER_DEPARTED_SOULKEEPER;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Devoted Grafkeeper: When this creature enters, mill two cards.
// Whenever you cast a spell from your graveyard, tap target creature you don't control.
// Disturb {1}{W}{U} (You may cast this card from your graveyard transformed for its disturb cost.)
// // Departed Soulkeeper: Flying
// This creature can block only creatures with flying.
// If Departed Soulkeeper would be put into a graveyard from anywhere, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEVOTED_GRAFKEEPER_DEPARTED_SOULKEEPER,
        "Devoted Grafkeeper",
        "{W}{U}",
        &["Human", "Peasant"],
        2,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::Mill {
            player: PlayerRef::Controller,
            count: Amount::Fixed(2),
        })
        .with_text("When this creature enters, mill two cards."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell()
                    .cast_from(FilterZone::Graveyard)
                    .you_own(),
            ),
            vec![TargetSpec::object(opponents_creature())],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text(
            "Whenever you cast a spell from your graveyard, tap target creature you don't control.",
        ),
    )
    .with_ability(Ability::disturb("{1}{W}{U}"))
    .with_back_face(
        CardDefinition::creature(
            DEVOTED_GRAFKEEPER_DEPARTED_SOULKEEPER,
            "Departed Soulkeeper",
            "",
            &["Spirit"],
            3,
            1,
        )
        .with_color_indicator(&[Color::White, Color::Blue])
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::can_block_only(
                ObjectFilter::creature().with_keyword(Keyword::Flying),
            ),
        }))
        .with_ability(exile_instead_of_graveyard()),
    )
}
