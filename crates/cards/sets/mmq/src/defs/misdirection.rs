use crate::helpers::*;
use crate::ids::MISDIRECTION;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Misdirection: You may exile a blue card from your hand rather than pay this spell's mana cost.
// Change the target of target spell with a single target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MISDIRECTION, "Misdirection", "{3}{U}{U}")
        // Rule 118.9: an alternative cost.
        .with_ability(Ability::AlternativeCost {
            cost: cost("{0}"),
            condition: None,
            additional: vec![Cost::ExileMatching(
                ObjectFilter::card_in_hand().color(Color::Blue),
            )],
            spend_only_mana_from: None,
        })
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::spell().with_single_target(),
            )],
            Effect::change_target(0),
        )
}
