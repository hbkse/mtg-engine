use crate::helpers::*;
use crate::ids::GIDEONS_MEMORIAL;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gideon's Memorial: Creature tokens you control get +1/+0 and have vigilance.
// {T}: Add one mana of any color. Spend this mana only to cast a planeswalker spell.
// {1}{W}, Discard this card: It deals 4 damage to target attacking or blocking creature.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GIDEONS_MEMORIAL, "Gideon's Memorial", "{1}{W}")
        .legendary()
        .with_ability(Ability::anthem(creatures_you_control().token(true), 1, 0))
        .with_ability(Ability::grant(creatures_you_control().token(true), Vigilance))
        .with_ability(Ability::Activated(ActivatedAbility {
            mana_ability: true,
            ..ActivatedAbility::new(
                vec![Cost::Tap],
                vec![],
                Effect::ProduceMana {
                    mana: ManaProduce::Choice {
                        options: vec![
                            ManaType::White,
                            ManaType::Blue,
                            ManaType::Black,
                            ManaType::Red,
                            ManaType::Green,
                        ],
                        count: 1,
                    },
                    restriction: Some(ManaRestriction {
                        other_costs: false,
                        equip_abilities: false,
                        spells: Some(ObjectFilter::spell().with_type(Planeswalker)),
                        abilities_of: None,
                        ..Default::default()
                    }),
                    rider: None,
                    persistent: false,
                },
            )
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{1}{W}"), Cost::DiscardThis],
                vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
                Effect::damage(4, 0),
            )
            .with_text("{1}{W}, Discard this card: It deals 4 damage to target attacking or blocking creature."),
        )
}
