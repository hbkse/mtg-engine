use crate::helpers::*;
use crate::ids::GHITU_ENCAMPMENT;
use mtg_engine_core::ability::{Ability, Keyword::FirstStrike};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::state::ContinuousEffectKind;

// Ghitu Encampment: This land enters tapped.
// {T}: Add {R}.
// {1}{R}: This land becomes a 2/1 red Warrior creature with first strike until end of turn. It's still a land. (It deals combat damage before creatures without first strike.)
pub fn card() -> CardDefinition {
    CardDefinition::land(GHITU_ENCAMPMENT, "Ghitu Encampment")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(ManaType::Red))
        .with_ability(
            Ability::activated(
                vec![mana("{1}{R}")],
                vec![],
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        add_subtypes: vec!["Warrior".into()],
                        set_colors: Some(vec![Color::Red]),
                        add_abilities: vec![Ability::Keyword(FirstStrike)],
                        set_base_pt: Some((2, 1)),
                        ..Default::default()
                    }),
                ),
            )
            .with_text("{1}{R}: This land becomes a 2/1 red Warrior creature with first strike until end of turn. It's still a land."),
        )
}
