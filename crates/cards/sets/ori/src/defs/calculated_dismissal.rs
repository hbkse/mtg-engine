use crate::helpers::*;
use crate::ids::CALCULATED_DISMISSAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Calculated Dismissal: Counter target spell unless its controller pays {3}.
// Spell mastery — If there are two or more instant and/or sorcery cards in your graveyard, scry 2. (To scry 2, look at the top two cards of your library, then put any number of them on the bottom and the rest on top in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(CALCULATED_DISMISSAL, "Calculated Dismissal", "{2}{U}").spell(
        vec![TargetSpec::object(ObjectFilter::spell())],
        Effect::seq(vec![
            // Rule 118.12: "unless its controller pays".
            Effect::PayOrElse {
                payer: PlayerRef::ControllerOfTarget(0),
                cost: ResolutionCost::Mana {
                    mana: cost("{3}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::counter(0))),
            },
            Effect::If {
                condition: Condition::AmountAtLeast {
                    amount: count(instant_or_sorcery_in_your_graveyard()),
                    n: 2,
                },
                then: Box::new(Effect::scry(2)),
                otherwise: None,
            },
        ]),
    )
}
