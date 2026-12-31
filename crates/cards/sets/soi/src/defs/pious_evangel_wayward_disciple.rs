use crate::helpers::*;
use crate::ids::PIOUS_EVANGEL_WAYWARD_DISCIPLE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Pious Evangel: Whenever this creature or another creature you control enters, you gain 1 life.
// {2}, {T}, Sacrifice another permanent: Transform this creature.
// // Wayward Disciple: Whenever this creature or another creature you control dies, target opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PIOUS_EVANGEL_WAYWARD_DISCIPLE,
        "Pious Evangel",
        "{2}{W}",
        &["Human", "Cleric"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(this_or(creatures_you_control())),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Whenever this creature or another creature you control enters, you gain 1 life."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}"),
                Cost::Tap,
                Cost::SacrificeMatching(ObjectFilter::permanent().you_control().other()),
            ],
            vec![],
            Effect::Transform(Objects::This),
        )
        .with_text("{2}, {T}, Sacrifice another permanent: Transform this creature."),
    )
    .with_back_face(
        CardDefinition::creature(
            PIOUS_EVANGEL_WAYWARD_DISCIPLE,
            "Wayward Disciple",
            "",
            &["Human", "Cleric"],
            2,
            4,
        )
        .with_color_indicator(&[Color::Black])
        .with_ability(
            Ability::triggered(
                Trigger::dies(this_or(creatures_you_control())),
                vec![TargetSpec::opponent()],
                Effect::seq(vec![
                    lose(1, PlayerRef::Target(0)),
                    Effect::gain_life(1),
                ]),
            )
            .with_text("Whenever this creature or another creature you control dies, target opponent loses 1 life and you gain 1 life."),
        ),
    )
}
