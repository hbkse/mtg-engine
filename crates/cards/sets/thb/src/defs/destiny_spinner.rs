use crate::helpers::*;
use crate::ids::DESTINY_SPINNER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Destiny Spinner: Creature and enchantment spells you control can't be countered.
// {3}{G}: Target land you control becomes an X/X Elemental creature with trample and haste until end of turn, where X is the number of enchantments you control. It's still a land.
pub fn card() -> CardDefinition {
    let enchantments = || {
        count(
            ObjectFilter::permanent()
                .with_type(CardType::Enchantment)
                .you_control(),
        )
    };
    CardDefinition::creature(
        DESTINY_SPINNER,
        "Destiny Spinner",
        "{1}{G}",
        &["Human"],
        2,
        3,
    )
    .also_type(CardType::Enchantment)
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell()
            .you_control()
            .any_type(&[CardType::Creature, CardType::Enchantment]),
    )))
    .with_ability(
        Ability::activated(
            vec![mana("{3}{G}")],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
            )],
            Effect::seq(vec![
                Effect::until_end_of_turn(
                    Objects::Target(0),
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        add_subtypes: vec!["Elemental".into()],
                        add_abilities: vec![
                            Ability::Keyword(Keyword::Trample),
                            Ability::Keyword(Keyword::Haste),
                        ],
                        ..Default::default()
                    }),
                ),
                // X is the number of enchantments you control as this resolves.
                Effect::set_base_power_toughness(
                    Objects::Target(0),
                    enchantments(),
                    enchantments(),
                    true,
                ),
            ]),
        )
        .with_text("{3}{G}: Target land you control becomes an X/X Elemental creature with trample and haste until end of turn, where X is the number of enchantments you control. It's still a land."),
    )
}
