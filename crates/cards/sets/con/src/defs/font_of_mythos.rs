use crate::ids::FONT_OF_MYTHOS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::turn::Step;

// Font of Mythos: At the beginning of each player's draw step, that player draws two additional cards.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(FONT_OF_MYTHOS, "Font of Mythos", "{4}").with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Draw, Who::Any),
            vec![],
            Effect::DrawCards {
                player: PlayerRef::ActivePlayer,
                count: Amount::Fixed(2),
            },
        )
        .with_text(
            "At the beginning of each player's draw step, that player draws two additional cards.",
        ),
    )
}
