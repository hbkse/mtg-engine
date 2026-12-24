use crate::helpers::*;
use crate::ids::RAGING_RAVINE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::ContinuousEffectKind;

// Raging Ravine: This land enters tapped.
// {T}: Add {R} or {G}.
// {2}{R}{G}: Until end of turn, this land becomes a 3/3 red and green Elemental creature with "Whenever this creature attacks, put a +1/+1 counter on it." It's still a land.
pub fn card() -> CardDefinition {
    CardDefinition::land(RAGING_RAVINE, "Raging Ravine")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[ManaType::Red, ManaType::Green]))
        .with_ability(
            Ability::activated(
                vec![mana("{2}{R}{G}")],
                vec![],
                Effect::seq(vec![
                    Effect::until_end_of_turn(
                        Objects::This,
                        ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_types: vec![CardType::Creature],
                            add_subtypes: vec!["Elemental".to_string()],
                            set_colors: Some(vec![Color::Red, Color::Green]),
                            set_base_pt: Some((3, 3)),
                            add_abilities: vec![Ability::triggered(
                                Trigger::this_attacks(),
                                vec![],
                                put_counters(Objects::This, CounterKind::PlusOnePlusOne, 1),
                            )
                            .with_text("Whenever this creature attacks, put a +1/+1 counter on it.")],
                            ..Default::default()
                        }),
                    ),
                ]),
            )
            .with_text("{2}{R}{G}: Until end of turn, this land becomes a 3/3 red and green Elemental creature with \"Whenever this creature attacks, put a +1/+1 counter on it.\" It's still a land."),
        )
}
