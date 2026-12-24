use crate::ids::CONCERTED_EFFORT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{AbilitiesOf, CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Concerted Effort: At the beginning of each upkeep, creatures you control gain flying until end of turn if a creature you control has flying. The same is true for fear, first strike, double strike, landwalk, protection, trample, and vigilance.
pub fn card() -> CardDefinition {
    let yours = || ObjectFilter::creature().you_control();
    CardDefinition::enchantment(CONCERTED_EFFORT, "Concerted Effort", "{2}{W}{W}").with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Any),
            vec![],
            // Rules 611.2c / 613.1f: the creatures, and the abilities they
            // share, are fixed as it resolves (they keep them if the one
            // that had it leaves).
            Effect::Continuous {
                what: Objects::Matching(yours()),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_abilities_of: Some(AbilitiesOf {
                        from: yours(),
                        keywords: vec![
                            Keyword::Flying,
                            Keyword::Fear,
                            Keyword::FirstStrike,
                            Keyword::DoubleStrike,
                            Keyword::Trample,
                            Keyword::Vigilance,
                        ],
                        landwalk: true,
                        protection: true,
                    }),
                    ..Default::default()
                }),
                until_end_of_turn: true,
            },
        )
        .with_text("At the beginning of each upkeep, creatures you control gain flying until end of turn if a creature you control has flying. The same is true for fear, first strike, double strike, landwalk, protection, trample, and vigilance."),
    )
}
