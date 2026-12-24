use crate::helpers::*;
use crate::ids::JECHT_RELUCTANT_GUARDIAN_BRASKAS_FINAL_AEON;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Jecht, Reluctant Guardian: Menace
// Whenever Jecht deals combat damage to a player, you may exile it, then return it to the battlefield transformed under its owner's control.
// // Braska's Final Aeon: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I, II — Jecht Beam — Each opponent discards a card and you draw a card.
// III — Ultimate Jecht Shot — Each opponent sacrifices two creatures of their choice.
// Menace
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JECHT_RELUCTANT_GUARDIAN_BRASKAS_FINAL_AEON,
        "Jecht, Reluctant Guardian",
        "{3}{B}",
        &["Human", "Warrior"],
        4,
        3,
    )
    .legendary()
    .with_keywords(&[Menace])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    // Only this very permanent: a Jecht that already left
                    // the battlefield isn't exiled from its new zone.
                    Effect::exile(Objects::Matching(ObjectFilter::attached_self())).named("exiled"),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("exiled"),
                            n: 1,
                        },
                        Effect::put_onto_battlefield_transformed(Objects::named("exiled"), PlayerRef::OwnerOfThis, None),
                    ),
                ])),
            },
        )
        .with_text("Whenever Jecht deals combat damage to a player, you may exile it, then return it to the battlefield transformed under its owner's control."),
    )
    .with_back_face(
        CardDefinition::saga(
            JECHT_RELUCTANT_GUARDIAN_BRASKAS_FINAL_AEON,
            "Braska's Final Aeon",
            "",
        )
        .also_type(CardType::Creature)
        .with_subtypes(&["Saga", "Nightmare"])
        .with_pt(7, 7)
        .legendary()
        .with_color_indicator(&[Color::Black])
        .with_keywords(&[Menace])
        .with_ability(
            Ability::chapter(
                &[1, 2],
                vec![],
                Effect::seq(vec![
                    discard_for(1, PlayerRef::EachOpponent),
                    Effect::draw(1),
                ]),
            )
            .with_text("I, II — Jecht Beam — Each opponent discards a card and you draw a card."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::PlayerSacrifices {
                    // Rule 101.4: each player chooses in turn order, then all of them
                    // are sacrificed at once.
                    player: PlayerRef::EachOpponent,
                    filter: ObjectFilter::creature(),
                    count: Amount::Fixed(2),
                },
            )
            .with_text("III — Ultimate Jecht Shot — Each opponent sacrifices two creatures of their choice."),
        ),
    )
}
