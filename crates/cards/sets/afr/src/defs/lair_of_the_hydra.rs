use crate::helpers::*;
use crate::ids::LAIR_OF_THE_HYDRA;
use mtg_engine_core::ability::{Ability, ActivatedAbility, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Lair of the Hydra: If you control two or more other lands, this land enters tapped.
// {T}: Add {G}.
// {X}{G}: Until end of turn, this land becomes an X/X green Hydra creature. It's still a land. X can't be 0.
pub fn card() -> CardDefinition {
    CardDefinition::land(LAIR_OF_THE_HYDRA, "Lair of the Hydra")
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
        .with_ability(Ability::tap_for_mana(ManaType::Green))
        .with_ability(
            Ability::Activated(ActivatedAbility {
                // Rules 107.3a / 602.2b: "X can't be 0", checked with the X announced.
                condition: Some(Condition::AmountAtLeast {
                    amount: Amount::X,
                    n: 1,
                }),
                ..ActivatedAbility::new(
                vec![mana("{X}{G}")],
                vec![],
                Effect::seq(vec![
                    Effect::until_end_of_turn(
                        Objects::This,
                        ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_types: vec![CardType::Creature],
                            add_subtypes: vec!["Hydra".into()],
                            set_colors: Some(vec![Color::Green]),
                            ..Default::default()
                        }),
                    ),
                    Effect::set_base_power_toughness(
                        Objects::This,
                        Amount::X,
                        Amount::X,
                        true,
                    ),
                ]),
            )})
            .with_text("{X}{G}: Until end of turn, this land becomes an X/X green Hydra creature. It's still a land. X can't be 0."),
        )
}
