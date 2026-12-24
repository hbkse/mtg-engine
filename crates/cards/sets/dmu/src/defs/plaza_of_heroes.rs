use crate::helpers::*;
use crate::ids::PLAZA_OF_HEROES;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects};
use mtg_engine_core::mana::{ManaRestriction, ManaType::*};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Plaza of Heroes: {T}: Add {C}.
// {T}: Add one mana of any color. Spend this mana only to cast a legendary spell.
// {T}: Add one mana of any color among legendary permanents you control.
// {3}, {T}, Exile this land: Target legendary creature gains hexproof and indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(PLAZA_OF_HEROES, "Plaza of Heroes")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            },
            restriction: Some(ManaRestriction {
                spells: Some(ObjectFilter::spell().supertype(Supertype::Legendary)),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        }))
        .with_ability(tap_mana_ability(Effect::produce(
            ManaProduce::AnyCombination {
                count: Amount::Fixed(1),
                options: all_colors(),
                colors_of: Some(
                    ObjectFilter::permanent()
                        .supertype(Supertype::Legendary)
                        .you_control(),
                ),
            },
        )))
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap, Cost::ExileThis],
                vec![TargetSpec::object(
                    ObjectFilter::creature().supertype(Supertype::Legendary),
                )],
                Effect::seq(vec![
                    Effect::gain_keyword(Objects::Target(0), Keyword::Hexproof),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
                ]),
            )
            .with_text("{3}, {T}, Exile this land: Target legendary creature gains hexproof and indestructible until end of turn."),
        )
}
