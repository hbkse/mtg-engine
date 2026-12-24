use crate::helpers::*;
use crate::ids::FAERIE_CONCLAVE;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::state::ContinuousEffectKind;

// Faerie Conclave: This land enters tapped.
// {T}: Add {U}.
// {1}{U}: This land becomes a 2/1 blue Faerie creature with flying until end of turn. It's still a land.
pub fn card() -> CardDefinition {
    CardDefinition::land(FAERIE_CONCLAVE, "Faerie Conclave")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(ManaType::Blue))
        .with_ability(
            Ability::activated(
                vec![mana("{1}{U}")],
                vec![],
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        add_subtypes: vec!["Faerie".into()],
                        set_colors: Some(vec![Color::Blue]),
                        add_abilities: vec![Ability::Keyword(Flying)],
                        set_base_pt: Some((2, 1)),
                        ..Default::default()
                    }),
                ),
            )
            .with_text("{1}{U}: This land becomes a 2/1 blue Faerie creature with flying until end of turn. It's still a land."),
        )
}
