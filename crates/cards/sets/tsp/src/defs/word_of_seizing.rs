use crate::ids::WORD_OF_SEIZING;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Word of Seizing: Split second (As long as this spell is on the stack, players can't cast spells or activate abilities that aren't mana abilities.)
// Untap target permanent and gain control of it until end of turn. It gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WORD_OF_SEIZING, "Word of Seizing", "{3}{R}{R}")
        .with_keywords(&[Keyword::SplitSecond])
        .spell(
            vec![TargetSpec::permanent()],
            Effect::seq(vec![
                Effect::Untap(Objects::Target(0)),
                Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: true,
                },
                Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
            ]),
        )
}
