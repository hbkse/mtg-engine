use crate::helpers::*;
use crate::ids::WOLFKIN_OUTCAST_WEDDING_CRASHER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Wolfkin Outcast: This spell costs {2} less to cast if you control a Wolf or Werewolf.
// Daybound (If a player casts no spells during their own turn, it becomes night next turn.)
// // Wedding Crasher: Whenever this creature or another Wolf or Werewolf you control dies, draw a card.
// Nightbound (If a player casts at least two spells during their own turn, it becomes day next turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WOLFKIN_OUTCAST_WEDDING_CRASHER,
        "Wolfkin Outcast",
        "{5}{G}",
        &["Human", "Werewolf"],
        5,
        4,
    )
    .with_ability(Ability::CostsLess {
        amount: 2,
        per: None,
        condition: Some(you_control_one(
            ObjectFilter::permanent()
                .subtype("Wolf")
                .subtype("Werewolf")
                .you_control(),
        )),
    })
    .with_ability(Ability::daybound())
    .with_back_face(
        CardDefinition::creature(
            WOLFKIN_OUTCAST_WEDDING_CRASHER,
            "Wedding Crasher",
            "",
            &["Werewolf"],
            6,
            5,
        )
        .with_color_indicator(&[Color::Green])
        .with_ability(
            Ability::triggered(
                Trigger::dies(this_or(
                    ObjectFilter::permanent()
                        .you_control()
                        .subtype("Wolf")
                        .subtype("Werewolf"),
                )),
                vec![],
                Effect::draw(1),
            )
            .with_text(
                "Whenever this creature or another Wolf or Werewolf you control dies, draw a card.",
            ),
        )
        .with_ability(Ability::nightbound()),
    )
}
