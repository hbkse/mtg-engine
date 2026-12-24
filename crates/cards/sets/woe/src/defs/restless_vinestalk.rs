use crate::helpers::*;
use crate::ids::RESTLESS_VINESTALK;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Restless Vinestalk: This land enters tapped.
// {T}: Add {G} or {U}.
// {3}{G}{U}: Until end of turn, this land becomes a 5/5 green and blue Plant creature with trample. It's still a land.
// Whenever this land attacks, up to one other target creature has base power and toughness 3/3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(RESTLESS_VINESTALK, "Restless Vinestalk")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[ManaType::Green, ManaType::Blue]))
        .with_ability(
            Ability::activated(
                vec![mana("{3}{G}{U}")],
                vec![],
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        add_subtypes: vec!["Plant".into()],
                        set_colors: Some(vec![Color::Green, Color::Blue]),
                        set_base_pt: Some((5, 5)),
                        add_abilities: vec![Ability::Keyword(Trample)],
                        ..Default::default()
                    }),
                ),
            )
            .with_text("{3}{G}{U}: Until end of turn, this land becomes a 5/5 green and blue Plant creature with trample. It's still a land."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(ObjectFilter::creature().other()).optional()],
                Effect::set_base_power_toughness(
                    Objects::Target(0),
                    Amount::Fixed(3),
                    Amount::Fixed(3),
                    true,
                ),
            )
            .with_text("Whenever this land attacks, up to one other target creature has base power and toughness 3/3 until end of turn."),
        )
}
