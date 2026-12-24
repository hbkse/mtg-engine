use crate::helpers::*;
use crate::ids::SIGHT_OF_THE_SCALELORDS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

use mtg_engine_core::turn::Step;

// Sight of the Scalelords: At the beginning of combat on your turn, creatures you control with toughness 4 or greater get +2/+2 and gain vigilance until end of turn.
pub fn card() -> CardDefinition {
    let big = || Objects::Matching(creatures_you_control().min_toughness(4));
    CardDefinition::enchantment(SIGHT_OF_THE_SCALELORDS, "Sight of the Scalelords", "{4}{G}").with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::seq(vec![
                Effect::Pump { what: big(), power: Amount::Fixed(2), toughness: Amount::Fixed(2) },
                Effect::gain_keyword(big(), Keyword::Vigilance),
            ]),
        )
        .with_text("At the beginning of combat on your turn, creatures you control with toughness 4 or greater get +2/+2 and gain vigilance until end of turn."),
    )
}
