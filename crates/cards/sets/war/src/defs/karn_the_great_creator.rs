use crate::ids::KARN_THE_GREAT_CREATOR;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects, Quantity};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Karn, the Great Creator: Activated abilities of artifacts your opponents control can't be activated.
// +1: Until your next turn, up to one target noncreature artifact becomes an artifact creature with power and toughness each equal to its mana value.
// −2: You may reveal an artifact card you own from outside the game or choose a face-up artifact card you own in exile. Put that card into your hand.
pub fn card() -> CardDefinition {
    // Rules 613.4b / 611.2d: base power and toughness computed for the
    // artifact it affects.
    let mana_value = || Amount::Quantity {
        of: Objects::Affected,
        what: Quantity::ManaValue,
    };
    CardDefinition::planeswalker(
        KARN_THE_GREAT_CREATOR,
        "Karn, the Great Creator",
        "{4}",
        "Karn",
        5,
    )
    .legendary()
    // Rule 602.5.
    .with_ability(Ability::Static(StaticAbility::cant_be_activated(
        ObjectFilter::permanent()
            .with_type(CardType::Artifact)
            .opponent_controls(),
    )))
    .with_ability(
        Ability::loyalty(
            1,
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .not_type(CardType::Creature),
            )
            .optional()],
            // Rule 611.2a: "until your next turn".
            Effect::UntilYourNextTurn(Box::new(Effect::Continuous {
                what: Objects::Target(0),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    set_base_pt_amounts: Some((mana_value(), mana_value())),
                    ..Default::default()
                }),
                until_end_of_turn: true,
            })),
        )
        .with_text("+1: Until your next turn, up to one target noncreature artifact becomes an artifact creature with power and toughness each equal to its mana value."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![],
            // Rules 400.11b / 406.3.
            Effect::from_outside_game_to_hand(
                ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact),
            )
            .or_choose(
                ObjectFilter::in_zone(FilterZone::Exile)
                    .you_own()
                    .face_down(false)
                    .with_type(CardType::Artifact),
            ),
        )
        .with_text("−2: You may reveal an artifact card you own from outside the game or choose a face-up artifact card you own in exile. Put that card into your hand."),
    )
}
