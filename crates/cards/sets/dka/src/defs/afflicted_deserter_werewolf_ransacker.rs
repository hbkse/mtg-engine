use crate::helpers::*;
use crate::ids::AFFLICTED_DESERTER_WEREWOLF_RANSACKER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Afflicted Deserter: At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
// // Werewolf Ransacker: Whenever this creature transforms into Werewolf Ransacker, you may destroy target artifact. If that artifact is put into a graveyard this way, this creature deals 3 damage to that artifact's controller.
// At the beginning of each upkeep, if a player cast two or more spells last turn, transform this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AFFLICTED_DESERTER_WEREWOLF_RANSACKER, "Afflicted Deserter", "{3}{R}", &["Human", "Werewolf"], 3, 2)
        .with_ability(werewolf_transform_front())
        .with_back_face(
            CardDefinition::creature(AFFLICTED_DESERTER_WEREWOLF_RANSACKER, "Werewolf Ransacker", "", &["Werewolf"], 5, 4)
                .with_color_indicator(&[Color::Red])
                .with_ability(
                    Ability::triggered(
                        Trigger::transforms_into_this(),
                        vec![TargetSpec::object(
                            ObjectFilter::permanent().with_type(CardType::Artifact),
                        )],
                        Effect::Optional {
                            effect: Box::new(Effect::seq(vec![
                                Effect::Destroy(Objects::Target(0)),
                                Effect::when(
                                    Condition::Happened {
                                        event: EventFilter::dies(
                                            ObjectFilter::permanent().with_type(CardType::Artifact),
                                        ),
                                        window: Window::ThisResolution,
                                    },
                                    Effect::DealDamage {
                                        from: Objects::This,
                                        to: DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
                                        amount: Amount::Fixed(3),
                                    },
                                ),
                            ])),
                        },
                    )
                    .with_text("Whenever this creature transforms into Werewolf Ransacker, you may destroy target artifact. If that artifact is put into a graveyard this way, this creature deals 3 damage to that artifact's controller."),
                )
                .with_ability(werewolf_transform_back()),
        )
}
