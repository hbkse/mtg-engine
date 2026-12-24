use crate::helpers::*;
use crate::ids::REAP;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Reap: Return up to X target cards from your graveyard to your hand, where X is the number of black permanents target opponent controls as you cast this spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REAP, "Reap", "{1}{G}")
        // Rule 601.2c: X is counted as the targets are chosen, and not again.
        .spell(
            vec![
                TargetSpec::opponent(),
                TargetSpec::object(ObjectFilter::card_in_graveyard().you_control()).up_to(count(
                    ObjectFilter::permanent()
                        .color(Color::Black)
                        .controlled_by_target(0),
                )),
            ],
            Effect::ReturnToHand(Objects::EachTarget),
        )
}
