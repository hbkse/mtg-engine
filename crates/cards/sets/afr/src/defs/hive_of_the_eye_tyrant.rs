use crate::helpers::*;
use crate::ids::HIVE_OF_THE_EYE_TYRANT;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Hive of the Eye Tyrant: If you control two or more other lands, this land enters tapped.
// {T}: Add {B}.
// {3}{B}: Until end of turn, this land becomes a 3/3 black Beholder creature with menace and "Whenever this creature attacks, exile target card from defending player's graveyard." It's still a land.
pub fn card() -> CardDefinition {
    CardDefinition::land(HIVE_OF_THE_EYE_TYRANT, "Hive of the Eye Tyrant")
        // Rule 614.1c: enters tapped while you control two or more other lands.
        .with_ability(Ability::as_long_as(
            Condition::AmountAtLeast {
                amount: count(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control()
                        .other(),
                ),
                n: 2,
            },
            StaticAbility::EntersTapped {
                filter: ObjectFilter::attached_self(),
            },
        ))
        .with_ability(Ability::tap_for_mana(ManaType::Black))
        .with_ability(
            Ability::activated(
                vec![mana("{3}{B}")],
                vec![],
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        add_subtypes: vec!["Beholder".into()],
                        set_colors: Some(vec![Color::Black]),
                        add_abilities: vec![
                            Ability::Keyword(Keyword::Menace),
                            Ability::triggered(
                                Trigger::this_attacks(),
                                vec![TargetSpec::object(
                                    ObjectFilter::card_in_graveyard()
                                        .controlled_by(ControllerFilter::DefendingPlayer),
                                )],
                                Effect::exile(Objects::Target(0)),
                            )
                            .with_text("Whenever this creature attacks, exile target card from defending player's graveyard."),
                        ],
                        set_base_pt: Some((3, 3)),
                        ..Default::default()
                    }),
                ),
            )
            .with_text("{3}{B}: Until end of turn, this land becomes a 3/3 black Beholder creature with menace and \"Whenever this creature attacks, exile target card from defending player's graveyard.\" It's still a land."),
        )
}
