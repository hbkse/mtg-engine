use crate::helpers::*;
use crate::ids::HUNTMASTER_OF_THE_FELLS_RAVAGER_OF_THE_FELLS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetFilter, TargetSpec};

// Huntmaster of the Fells: Whenever this creature enters or transforms into Huntmaster of the Fells, create a 2/2 green Wolf creature token and you gain 2 life.
// At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
// // Ravager of the Fells: Trample
// Whenever this creature transforms into Ravager of the Fells, it deals 2 damage to target opponent or planeswalker and 2 damage to up to one target creature that player or that planeswalker's controller controls.
// At the beginning of each upkeep, if a player cast two or more spells last turn, transform this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HUNTMASTER_OF_THE_FELLS_RAVAGER_OF_THE_FELLS, "Huntmaster of the Fells", "{2}{R}{G}", &["Human", "Werewolf"], 2, 2)
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::transforms_into_this()]),
                vec![],
                Effect::seq(vec![
                    Effect::create_tokens(token("dka", token_ids::WOLF_2_2_GREEN), 1),
                    Effect::gain_life(2),
                ]),
            )
            .with_text("Whenever this creature enters or transforms into Huntmaster of the Fells, create a 2/2 green Wolf creature token and you gain 2 life."),
        )
        .with_ability(werewolf_transform_front())
        .with_back_face(
            CardDefinition::creature(HUNTMASTER_OF_THE_FELLS_RAVAGER_OF_THE_FELLS, "Ravager of the Fells", "", &["Werewolf"], 4, 4)
                .with_color_indicator(&[Color::Red, Color::Green])
                .with_keywords(&[Keyword::Trample])
                .with_ability(
                    Ability::triggered(
                        Trigger::transforms_into_this(),
                        vec![
                            TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                                TargetFilter::Player(ControllerFilter::Opponent),
                                TargetFilter::Object(
                                    ObjectFilter::permanent().with_type(CardType::Planeswalker),
                                ),
                            ])),
                            TargetSpec::object(
                                ObjectFilter::creature().controlled_by_target_or_its_controller(0),
                            )
                            .optional().separate_word(),
                        ],
                        Effect::seq(vec![
                            Effect::DealDamage {
                                from: Objects::This,
                                to: DamageTo::Target(0),
                                amount: Amount::Fixed(2),
                            },
                            Effect::DealDamage {
                                from: Objects::This,
                                to: DamageTo::Target(1),
                                amount: Amount::Fixed(2),
                            },
                        ]),
                    )
                    .with_text("Whenever this creature transforms into Ravager of the Fells, it deals 2 damage to target opponent or planeswalker and 2 damage to up to one target creature that player or that planeswalker's controller controls."),
                )
                .with_ability(werewolf_transform_back()),
        )
}
