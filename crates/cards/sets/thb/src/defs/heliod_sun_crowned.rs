use crate::helpers::*;
use crate::ids::HELIOD_SUN_CROWNED;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Heliod, Sun-Crowned: Indestructible
// As long as your devotion to white is less than five, Heliod isn't a creature.
// Whenever you gain life, put a +1/+1 counter on target creature or enchantment you control.
// {1}{W}: Another target creature gains lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HELIOD_SUN_CROWNED,
        "Heliod, Sun-Crowned",
        "{2}{W}",
        &["God"],
        5,
        5,
    )
    .legendary()
    .also_type(CardType::Enchantment)
    .with_keywords(&[Keyword::Indestructible])
    .with_ability(god(vec![Color::White], 5))
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .any_type(&[CardType::Creature, CardType::Enchantment])
                    .you_control(),
            )],
            plus_one_counter(Objects::Target(0)),
        )
        .with_text("Whenever you gain life, put a +1/+1 counter on target creature or enchantment you control."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}")],
            vec![TargetSpec::object(ObjectFilter::creature().other())],
            Effect::gain_keyword(Objects::Target(0), Keyword::Lifelink),
        )
        .with_text("{1}{W}: Another target creature gains lifelink until end of turn."),
    )
}
