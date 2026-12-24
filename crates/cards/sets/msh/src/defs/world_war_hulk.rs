use crate::helpers::*;
use crate::ids::WORLD_WAR_HULK;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// World War Hulk: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — The next red or green creature spell you cast this turn can be cast without paying its mana cost.
// II — Put three +1/+1 counters on target creature you control.
// III — Choose target creature you control. Until end of turn, double its power and toughness and it gains trample.
pub fn card() -> CardDefinition {
    let target = || vec![TargetSpec::object(ObjectFilter::creature().you_control())];
    CardDefinition::saga(WORLD_WAR_HULK, "World War Hulk", "{3}{G}{G}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                // Rules 611.2f / 118.9: used up by the next matching spell.
                Effect::NextSpellThisTurn {
                    spells: ObjectFilter::spell()
                        .with_type(CardType::Creature)
                        .color(Color::Red)
                        .color(Color::Green),
                    ability: Box::new(Ability::Static(StaticAbility::cast_without_paying_mana_cost(ObjectFilter::spell(), Who::You))),
                },
            )
            .with_text("I — The next red or green creature spell you cast this turn can be cast without paying its mana cost."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                target(),
                put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 3),
            )
            .with_text("II — Put three +1/+1 counters on target creature you control."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                target(),
                Effect::seq(vec![
                    // Rules 701.10a-b: +X/+Y, X and Y its power and toughness.
                    Effect::double_power_toughness(Objects::Target(0)),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
                ]),
            )
            .with_text("III — Choose target creature you control. Until end of turn, double its power and toughness and it gains trample."),
        )
}
