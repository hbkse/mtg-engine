use crate::helpers::*;
use crate::ids::PALADIN_CLASS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Paladin Class: (Gain the next level as a sorcery to add its ability.)
// Spells your opponents cast during your turn cost {1} more to cast.
// {2}{W}: Level 2
// Creatures you control get +1/+1.
// {4}{W}: Level 3
// Whenever you attack, until end of turn, target attacking creature gets +1/+1 for each other attacking creature and gains double strike.
pub fn card() -> CardDefinition {
    CardDefinition::class(PALADIN_CLASS, "Paladin Class", "{W}")
        .with_ability(self_static(
            Condition::YourTurn,
            StaticAbility::CostIncrease {
                spells: ObjectFilter::spell().opponent_controls(),
                amount: 1,
            },
        ))
        .class_level(
            2,
            "{2}{W}",
            vec![Ability::anthem(creatures_you_control(), 1, 1)],
        )
        .class_level(
            3,
            "{4}{W}",
            vec![
                Ability::triggered(
                    Trigger::attack(Who::You, 1),
                    vec![TargetSpec::object(ObjectFilter::creature().attacking())],
                    Effect::seq(vec![
                        Effect::Pump {
                            what: Objects::Target(0),
                            power: count(ObjectFilter::creature().attacking().other_than_target(0)),
                            toughness: count(ObjectFilter::creature().attacking().other_than_target(0)),
                        },
                        Effect::gain_keyword(Objects::Target(0), Keyword::DoubleStrike),
                    ]),
                )
                .with_text("Whenever you attack, until end of turn, target attacking creature gets +1/+1 for each other attacking creature and gains double strike."),
            ],
        )
}
