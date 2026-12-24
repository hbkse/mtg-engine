use crate::helpers::*;
use crate::ids::ASSAULT_FORMATION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Assault Formation: Each creature you control assigns combat damage equal to its toughness rather than its power.
// {G}: Target creature with defender can attack this turn as though it didn't have defender.
// {2}{G}: Creatures you control get +0/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ASSAULT_FORMATION, "Assault Formation", "{1}{G}")
        .with_ability(Ability::Static(StaticAbility::AssignCombatDamageByToughness {
            filter: creatures_you_control(),
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{G}")],
                vec![TargetSpec::object(ObjectFilter::creature().with_keyword(Keyword::Defender))],
                Effect::gain_ability(
                    Objects::Target(0),
                    Ability::Static(StaticAbility::AttackAsThoughNoDefender { filter: ObjectFilter::attached_self() }),
                ),
            )
            .with_text("{G}: Target creature with defender can attack this turn as though it didn't have defender."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}{G}")],
                vec![],
                Effect::Pump {
                    what: Objects::Matching(creatures_you_control()),
                    power: Amount::Fixed(0),
                    toughness: Amount::Fixed(1),
                },
            )
            .with_text("{2}{G}: Creatures you control get +0/+1 until end of turn."),
        )
}
