use crate::helpers::*;
use crate::ids::CAVE_OF_THE_FROST_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Cave of the Frost Dragon: If you control two or more other lands, this land enters tapped.
// {T}: Add {W}.
// {4}{W}: This land becomes a 3/4 white Dragon creature with flying until end of turn. It's still a land.
pub fn card() -> CardDefinition {
    CardDefinition::land(CAVE_OF_THE_FROST_DRAGON, "Cave of the Frost Dragon")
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
        .with_ability(Ability::tap_for_mana(ManaType::White))
        .with_ability(
            Ability::activated(
                vec![mana("{4}{W}")],
                vec![],
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        add_subtypes: vec!["Dragon".into()],
                        set_colors: Some(vec![Color::White]),
                        add_abilities: vec![Ability::Keyword(Keyword::Flying)],
                        set_base_pt: Some((3, 4)),
                        ..Default::default()
                    }),
                ),
            )
            .with_text("{4}{W}: This land becomes a 3/4 white Dragon creature with flying until end of turn. It's still a land."),
        )
}
