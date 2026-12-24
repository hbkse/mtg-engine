use crate::helpers::*;
use crate::ids::ODRIC_LUNARCH_MARSHAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// Odric, Lunarch Marshal: At the beginning of each combat, creatures you control gain first strike until end of turn if a creature you control has first strike. The same is true for flying, deathtouch, double strike, haste, hexproof, indestructible, lifelink, menace, reach, skulk, trample, and vigilance.
pub fn card() -> CardDefinition {
    // Rules 611.2c / 702.11d: the abilities those creatures have as it
    // resolves, a hexproof variant ("hexproof from white") as it is.
    let share = Effect::Continuous {
        what: Objects::Matching(creatures_you_control()),
        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
            add_abilities_of: Some(AbilitiesOf {
                from: creatures_you_control(),
                keywords: vec![
                    Keyword::FirstStrike,
                    Keyword::Flying,
                    Keyword::Deathtouch,
                    Keyword::DoubleStrike,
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
    };
    // Rule 702.118: skulk.
    let skulk = Effect::when(
        control_at_least(
            ObjectFilter::creature().with_keyword_ability(KeywordAbility::Skulk, true),
            1,
        ),
        Effect::gain_ability(Objects::Matching(creatures_you_control()), Ability::skulk()),
    );
    CardDefinition::creature(ODRIC_LUNARCH_MARSHAL, "Odric, Lunarch Marshal", "{3}{W}", &["Human", "Soldier"], 3, 3)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(mtg_engine_core::turn::Step::BeginningOfCombat, Who::Any),
                vec![],
                Effect::seq(vec![share, skulk]),
            )
            .with_text("At the beginning of each combat, creatures you control gain first strike until end of turn if a creature you control has first strike. The same is true for flying, deathtouch, double strike, haste, hexproof, indestructible, lifelink, menace, reach, skulk, trample, and vigilance."),
        )
}
