use crate::helpers::*;
use crate::ids::CREEPERHULK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Creeperhulk: Trample
// {1}{G}: Until end of turn, target creature you control has base power and toughness 5/5 and gains trample.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CREEPERHULK, "Creeperhulk", "{3}{G}{G}", &["Plant", "Elemental"], 5, 5)
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}")],
            vec![TargetSpec::object(creatures_you_control())],
            Effect::seq(vec![
                Effect::set_base_power_toughness(
                    Objects::Target(0),
                    Amount::Fixed(5),
                    Amount::Fixed(5),
                    true,
                ),
                Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
            ]),
        )
        .with_text("{1}{G}: Until end of turn, target creature you control has base power and toughness 5/5 and gains trample."),
    )
}
