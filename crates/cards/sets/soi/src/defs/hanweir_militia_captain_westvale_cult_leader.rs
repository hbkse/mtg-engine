use crate::helpers::*;
use crate::ids::HANWEIR_MILITIA_CAPTAIN_WESTVALE_CULT_LEADER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;

// Hanweir Militia Captain: At the beginning of your upkeep, if you control four or more creatures, transform this creature.
// // Westvale Cult Leader: Westvale Cult Leader's power and toughness are each equal to the number of creatures you control.
// At the beginning of your end step, create a 1/1 white and black Human Cleric creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HANWEIR_MILITIA_CAPTAIN_WESTVALE_CULT_LEADER,
        "Hanweir Militia Captain",
        "{1}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::your_upkeep(),
            control_at_least(creatures_you_control(), 4),
            vec![],
            Effect::Transform(Objects::This),
        )
        .with_text("At the beginning of your upkeep, if you control four or more creatures, transform this creature."),
    )
    .with_back_face(
        CardDefinition::creature(
            HANWEIR_MILITIA_CAPTAIN_WESTVALE_CULT_LEADER,
            "Westvale Cult Leader",
            "",
            &["Human", "Cleric"],
            0,
            0,
        )
        .with_color_indicator(&[Color::White])
        .star_pt(true, true)
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: count(creatures_you_control()),
                toughness: count(creatures_you_control()),
            },
        ))
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                Effect::create_tokens(token("soi", token_ids::HUMAN_CLERIC_1_1_WHITE_BLACK), 1),
            )
            .with_text("At the beginning of your end step, create a 1/1 white and black Human Cleric creature token."),
        ),
    )
}
