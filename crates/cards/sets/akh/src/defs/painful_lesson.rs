use crate::helpers::*;
use crate::ids::PAINFUL_LESSON;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Painful Lesson: Target player draws two cards and loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PAINFUL_LESSON, "Painful Lesson", "{2}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::DrawCards {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(2),
            },
            lose(2, PlayerRef::Target(0)),
        ]),
    )
}
