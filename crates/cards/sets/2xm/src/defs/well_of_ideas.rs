use crate::ids::WELL_OF_IDEAS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::turn::Step;

// Well of Ideas: When this enchantment enters, draw two cards.
// At the beginning of each other player's draw step, that player draws an additional card.
// At the beginning of your draw step, draw two additional cards.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(WELL_OF_IDEAS, "Well of Ideas", "{5}{U}")
    .with_ability(Ability::when_enters(Effect::draw(2)).with_text("When this enchantment enters, draw two cards."))
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Draw, Who::Opponent),
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Triggering,
                count: Amount::Fixed(1),
            },
        )
        .with_text("At the beginning of each other player's draw step, that player draws an additional card."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Draw, Who::You),
            vec![],
            Effect::draw(2),
        )
        .with_text("At the beginning of your draw step, draw two additional cards."),
    )
}
