use crate::helpers::*;
use crate::ids::BLEEDING_EFFECT;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Bleeding Effect: At the beginning of combat on your turn, creatures you control gain flying until end of turn if a creature card in your graveyard has flying. The same is true for first strike, double strike, deathtouch, hexproof, indestructible, lifelink, menace, reach, trample, and vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BLEEDING_EFFECT, "Bleeding Effect", "{2}{W}{B}").with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            // Rules 611.2c / 613.1f: the creatures and the abilities are
            // fixed as it resolves; a variant ("hexproof from white") is
            // gained as it is.
            Effect::Continuous {
                what: Objects::Matching(creatures_you_control()),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_abilities_of: Some(AbilitiesOf {
                        from: creature_card_in_your_graveyard(),
                        keywords: vec![
                            Keyword::Flying,
                            Keyword::FirstStrike,
                            Keyword::DoubleStrike,
                            Keyword::Deathtouch,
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
        .with_text("At the beginning of combat on your turn, creatures you control gain flying until end of turn if a creature card in your graveyard has flying. The same is true for first strike, double strike, deathtouch, hexproof, indestructible, lifelink, menace, reach, trample, and vigilance."),
    )
}
