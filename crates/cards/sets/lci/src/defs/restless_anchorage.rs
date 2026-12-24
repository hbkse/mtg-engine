use crate::helpers::*;
use crate::ids::RESTLESS_ANCHORAGE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::state::ContinuousEffectKind;

// Restless Anchorage: This land enters tapped.
// {T}: Add {W} or {U}.
// {1}{W}{U}: Until end of turn, this land becomes a 2/3 white and blue Bird creature with flying. It's still a land.
// Whenever this land attacks, create a Map token.
pub fn card() -> CardDefinition {
    CardDefinition::land(RESTLESS_ANCHORAGE, "Restless Anchorage")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[ManaType::White, ManaType::Blue]))
        .with_ability(
            Ability::activated(
                vec![mana("{1}{W}{U}")],
                vec![],
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        add_subtypes: vec!["Bird".into()],
                        set_colors: Some(vec![Color::White, Color::Blue]),
                        add_abilities: vec![Ability::Keyword(Keyword::Flying)],
                        set_base_pt: Some((2, 3)),
                        ..Default::default()
                    }),
                ),
            )
            .with_text("{1}{W}{U}: Until end of turn, this land becomes a 2/3 white and blue Bird creature with flying. It's still a land."),
        )
        .with_ability(
            Ability::when_attacks(create_maps(Amount::Fixed(1)))
                .with_text("Whenever this land attacks, create a Map token."),
        )
}
