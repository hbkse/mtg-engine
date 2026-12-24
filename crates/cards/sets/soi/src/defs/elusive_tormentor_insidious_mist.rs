use crate::helpers::*;
use crate::ids::ELUSIVE_TORMENTOR_INSIDIOUS_MIST;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Elusive Tormentor: {1}, Discard a card: Transform this creature.
// // Insidious Mist: Hexproof, indestructible
// This creature can't block and can't be blocked.
// Whenever this creature attacks and isn't blocked, you may pay {2}{B}. If you do, transform it.
pub fn card() -> CardDefinition {
    let mist = CardDefinition::creature(
        ELUSIVE_TORMENTOR_INSIDIOUS_MIST,
        "Insidious Mist",
        "",
        &["Elemental"],
        0,
        1,
    )
    .with_color_indicator(&[Color::Blue])
    .with_keywords(&[Keyword::Hexproof, Keyword::Indestructible])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::AttacksAndIsntBlocked(ObjectFilter::attached_self()),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}{B}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::Transform(Objects::This))),
                otherwise: None,
            },
        )
        .with_text("Whenever this creature attacks and isn't blocked, you may pay {2}{B}. If you do, transform it."),
    );
    CardDefinition::creature(
        ELUSIVE_TORMENTOR_INSIDIOUS_MIST,
        "Elusive Tormentor",
        "{2}{B}{B}",
        &["Vampire", "Wizard"],
        4,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::DiscardCard],
            vec![],
            Effect::Transform(Objects::This),
        )
        .with_text("{1}, Discard a card: Transform this creature."),
    )
    .with_back_face(mist)
}
