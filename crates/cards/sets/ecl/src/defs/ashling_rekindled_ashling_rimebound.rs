use crate::helpers::*;
use crate::ids::ASHLING_REKINDLED_ASHLING_RIMEBOUND;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::{Color, ManaRestriction};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Ashling, Rekindled: Whenever this creature enters or transforms into Ashling, Rekindled, you may discard a card. If you do, draw a card.
// At the beginning of your first main phase, you may pay {U}. If you do, transform Ashling.
// // Ashling, Rimebound: Whenever this creature transforms into Ashling, Rimebound and at the beginning of your first main phase, add two mana of any one color. Spend this mana only to cast spells with mana value 4 or greater.
// At the beginning of your first main phase, you may pay {R}. If you do, transform Ashling.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ASHLING_REKINDLED_ASHLING_RIMEBOUND,
        "Ashling, Rekindled",
        "{1}{R}",
        &["Elemental", "Sorcerer"],
        1,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::transforms_into_this()]),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Discard { count: 1 },
                then: Some(Box::new(Effect::draw(1))),
                otherwise: None,
            },
        )
        .with_text("Whenever this creature enters or transforms into Ashling, Rekindled, you may discard a card. If you do, draw a card."),
    )
    .with_ability(first_main_phase_transform(
        "{U}",
        "At the beginning of your first main phase, you may pay {U}. If you do, transform Ashling.",
    ))
    .with_back_face(
        CardDefinition::creature(
            ASHLING_REKINDLED_ASHLING_RIMEBOUND,
            "Ashling, Rimebound",
            "",
            &["Elemental", "Wizard"],
            1,
            3,
        )
        .legendary()
        .with_color_indicator(&[Color::Blue])
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::transforms_into_this(),
                    Trigger::step_begins(Step::PrecombatMain, Who::You),
                ]),
                vec![],
                // Rule 106.6: a spending restriction on the mana.
                Effect::ProduceMana {
                    mana: ManaProduce::Choice {
                        options: all_colors(),
                        count: 2,
                    },
                    restriction: Some(ManaRestriction {
                        spells: Some(ObjectFilter::spell().min_mana_value(4)),
                        abilities_of: None,
                        other_costs: false,
                        equip_abilities: false,
                        ..Default::default()
                    }),
                    rider: None,
                    persistent: false,
                },
            )
            .with_text("Whenever this creature transforms into Ashling, Rimebound and at the beginning of your first main phase, add two mana of any one color. Spend this mana only to cast spells with mana value 4 or greater."),
        )
        .with_ability(first_main_phase_transform(
            "{R}",
            "At the beginning of your first main phase, you may pay {R}. If you do, transform Ashling.",
        )),
    )
}
