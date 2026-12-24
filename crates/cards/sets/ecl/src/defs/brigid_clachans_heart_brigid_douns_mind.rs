use crate::helpers::*;
use crate::ids::BRIGID_CLACHANS_HEART_BRIGID_DOUNS_MIND;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{Color, ManaType};

// Brigid, Clachan's Heart: Whenever this creature enters or transforms into Brigid, Clachan's Heart, create a 1/1 green and white Kithkin creature token.
// At the beginning of your first main phase, you may pay {G}. If you do, transform Brigid.
// // Brigid, Doun's Mind: {T}: Add X {G} or X {W}, where X is the number of other creatures you control.
// At the beginning of your first main phase, you may pay {W}. If you do, transform Brigid.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRIGID_CLACHANS_HEART_BRIGID_DOUNS_MIND,
        "Brigid, Clachan's Heart",
        "{2}{W}",
        &["Kithkin", "Warrior"],
        3,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::transforms_into_this()]),
            vec![],
            Effect::create_tokens(token("ecl", token_ids::KITHKIN), 1),
        )
        .with_text("Whenever this creature enters or transforms into Brigid, Clachan's Heart, create a 1/1 green and white Kithkin creature token."),
    )
    .with_ability(first_main_phase_transform(
        "{G}",
        "At the beginning of your first main phase, you may pay {G}. If you do, transform Brigid.",
    ))
    .with_back_face(
        CardDefinition::creature(
            BRIGID_CLACHANS_HEART_BRIGID_DOUNS_MIND,
            "Brigid, Doun's Mind",
            "",
            &["Kithkin", "Soldier"],
            3,
            2,
        )
        .legendary()
        .with_color_indicator(&[Color::Green])
        // Rule 605.1a: a mana ability ("X {G} or X {W}": one of the two
        // types, X of it).
        .with_ability(Ability::Activated(ActivatedAbility {
            mana_ability: true,
            ..ActivatedAbility::new(
                vec![Cost::Tap],
                vec![],
                Effect::produce(ManaProduce::ChoiceCounted {
                    options: vec![ManaType::Green, ManaType::White],
                    count: count(creatures_you_control().other()),
                }),
            )
        }))
        .with_ability(first_main_phase_transform(
            "{W}",
            "At the beginning of your first main phase, you may pay {W}. If you do, transform Brigid.",
        )),
    )
}
