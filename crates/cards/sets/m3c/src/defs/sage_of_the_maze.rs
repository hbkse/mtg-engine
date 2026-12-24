use crate::helpers::*;
use crate::ids::SAGE_OF_THE_MAZE;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, ManaProduce, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Sage of the Maze: {T}: Add two mana in any combination of colors.
// {T}: Until end of turn, target land you control becomes an X/X Citizen creature with haste in addition to its other types, where X is twice the number of Gates you control. Activate only as a sorcery.
// Tap an untapped Gate you control: Untap this creature.
pub fn card() -> CardDefinition {
    let gates = || ObjectFilter::permanent().subtype("Gate").you_control();
    let x = || Amount::Scaled(Box::new(count(gates())), 2);
    CardDefinition::creature(
        SAGE_OF_THE_MAZE,
        "Sage of the Maze",
        "{2}{G}",
        &["Elf", "Wizard"],
        1,
        3,
    )
    .with_ability(Ability::mana_ability(
        vec![Cost::Tap],
        Effect::produce(ManaProduce::AnyCombination {
            count: Amount::Fixed(2),
            options: all_colors(),
            colors_of: None,
        }),
    ))
    .with_ability(
        Ability::Activated(ActivatedAbility {
            sorcery_speed: true,
            ..ActivatedAbility::new(
                vec![Cost::Tap],
                vec![land_you_control()],
                Effect::seq(vec![
                    Effect::until_end_of_turn(
                        Objects::Target(0),
                        ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_types: vec![CardType::Creature],
                            add_subtypes: vec!["Citizen".to_string()],
                            add_abilities: vec![Ability::Keyword(Keyword::Haste)],
                            ..Default::default()
                        }),
                    ),
                    // Rule 608.2h: X once, as it resolves.
                    Effect::set_base_power_toughness(Objects::Target(0), x(), x(), true),
                ]),
            )
        })
        .with_text("{T}: Until end of turn, target land you control becomes an X/X Citizen creature with haste in addition to its other types, where X is twice the number of Gates you control. Activate only as a sorcery."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::tap_matching(gates().tapped(false), 1)],
            vec![],
            Effect::Untap(Objects::This),
        )
        .with_text("Tap an untapped Gate you control: Untap this creature."),
    )
}
