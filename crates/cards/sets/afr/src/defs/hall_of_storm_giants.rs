use crate::helpers::*;
use crate::ids::HALL_OF_STORM_GIANTS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Hall of Storm Giants: If you control two or more other lands, this land enters tapped.
// {T}: Add {U}.
// {5}{U}: Until end of turn, this land becomes a 7/7 blue Giant creature with ward {3}. It's still a land.
pub fn card() -> CardDefinition {
    CardDefinition::land(HALL_OF_STORM_GIANTS, "Hall of Storm Giants")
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
        .with_ability(Ability::tap_for_mana(ManaType::Blue))
        .with_ability(
            Ability::activated(
                vec![mana("{5}{U}")],
                vec![],
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        add_subtypes: vec!["Giant".into()],
                        set_colors: Some(vec![Color::Blue]),
                        add_abilities: vec![Ability::ward("{3}", 0)],
                        set_base_pt: Some((7, 7)),
                        ..Default::default()
                    }),
                ),
            )
            .with_text("{5}{U}: Until end of turn, this land becomes a 7/7 blue Giant creature with ward {3}. It's still a land. (Whenever it becomes the target of a spell or ability an opponent controls, counter it unless that player pays {3}.)"),
        )
}
