use crate::helpers::*;
use crate::ids::MAJESTIC_MYRIARCH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Majestic Myriarch: Majestic Myriarch's power and toughness are each equal to twice the number of creatures you control.
// At the beginning of each combat, this creature gains flying until end of turn if you control a creature with flying. The same is true for first strike, double strike, deathtouch, haste, hexproof, indestructible, lifelink, menace, reach, trample, and vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MAJESTIC_MYRIARCH, "Majestic Myriarch", "{4}{G}", &["Chimera"], 0, 0)
        .star_pt(true, true)
        .with_ability(Ability::Static(StaticAbility::CharacteristicPowerToughness {
            power: Amount::Scaled(Box::new(count(creatures_you_control())), 2),
            toughness: Amount::Scaled(Box::new(count(creatures_you_control())), 2),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::Any),
                vec![],
                // Rules 611.2c / 702.11d: the abilities those creatures have
                // as it resolves, a hexproof variant ("hexproof from white")
                // as it is.
                Effect::Continuous {
                    what: Objects::This,
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_abilities_of: Some(AbilitiesOf {
                            from: creatures_you_control(),
                            keywords: vec![
                                Keyword::Flying,
                                Keyword::FirstStrike,
                                Keyword::DoubleStrike,
                                Keyword::Deathtouch,
                                Keyword::Haste,
                                Keyword::Hexproof,
                                Keyword::Indestructible,
                                Keyword::Lifelink,
                                Keyword::Menace,
                                Keyword::Reach,
                                Keyword::Trample,
                                Keyword::Vigilance,
                            ],
                            landwalk: false,
                            protection: false,
                        }),
                        ..Default::default()
                    }),
                    until_end_of_turn: true,
                },
            )
            .with_text("At the beginning of each combat, this creature gains flying until end of turn if you control a creature with flying. The same is true for first strike, double strike, deathtouch, haste, hexproof, indestructible, lifelink, menace, reach, trample, and vigilance."),
        )
}
