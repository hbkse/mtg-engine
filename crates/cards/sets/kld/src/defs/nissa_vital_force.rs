use crate::helpers::*;
use crate::ids::NISSA_VITAL_FORCE;
use mtg_engine_core::ability::{Ability, Keyword::Haste, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects, PlayerRef};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Nissa, Vital Force: +1: Untap target land you control. Until your next turn, it becomes a 5/5 Elemental creature with haste. It's still a land.
// −3: Return target permanent card from your graveyard to your hand.
// −6: You get an emblem with "Whenever a land you control enters, you may draw a card."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        NISSA_VITAL_FORCE,
        "Nissa, Vital Force",
        "{3}{G}{G}",
        "Nissa",
        5,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
            )],
            Effect::seq(vec![
                Effect::Untap(Objects::Target(0)),
                // Rule 611.2a: until your next turn; it's still a land
                // (205.1b: in addition to its other types).
                Effect::UntilYourNextTurn(Box::new(Effect::seq(vec![
                    Effect::Continuous {
                        what: Objects::Target(0),
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_types: vec![CardType::Creature],
                            add_subtypes: vec!["Elemental".to_string()],
                            set_base_pt: Some((5, 5)),
                            ..Default::default()
                        }),
                        until_end_of_turn: true,
                    },
                    Effect::gain_keyword(Objects::Target(0), Haste),
                ]))),
            ]),
        )
        .with_text("+1: Untap target land you control. Until your next turn, it becomes a 5/5 Elemental creature with haste. It's still a land."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![TargetSpec::object(
                permanent_card(FilterZone::Graveyard).you_own(),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("−3: Return target permanent card from your graveyard to your hand."),
    )
    .with_ability(
        Ability::loyalty(
            -6,
            vec![],
            Effect::CreateEmblem {
                player: PlayerRef::Controller,
                abilities: vec![
                    Ability::triggered(
                        Trigger::enters(
                            ObjectFilter::permanent()
                                .with_type(CardType::Land)
                                .you_control(),
                        ),
                        vec![],
                        Effect::Optional {
                            effect: Box::new(Effect::draw(1)),
                        },
                    )
                    .with_text("Whenever a land you control enters, you may draw a card."),
                ],
            },
        )
        .with_text("−6: You get an emblem with \"Whenever a land you control enters, you may draw a card.\""),
    )
}
