use crate::ids::BOTTLED_CLOISTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Bottled Cloister: At the beginning of each opponent's upkeep, exile all cards from your hand face down.
// At the beginning of your upkeep, return all cards you own exiled with this artifact to your hand, then draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BOTTLED_CLOISTER, "Bottled Cloister", "{4}")
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::Opponent),
                vec![],
                Effect::ExileFaceDownWithSource(Objects::Matching(
                    ObjectFilter::card_in_hand().you_own(),
                )),
            )
            .with_text("At the beginning of each opponent's upkeep, exile all cards from your hand face down."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::seq(vec![
                    Effect::ReturnToHand(Objects::Matching(
                        ObjectFilter::card_in_exile().exiled_with_source().you_own(),
                    )),
                    Effect::draw(1),
                ]),
            )
            .with_text("At the beginning of your upkeep, return all cards you own exiled with this artifact to your hand, then draw a card."),
        )
}
