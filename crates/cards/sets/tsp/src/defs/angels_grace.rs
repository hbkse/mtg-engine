use crate::ids::ANGELS_GRACE;
use mtg_engine_core::ability::*;
use mtg_engine_core::ability::{ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::*;

// Angel's Grace: Split second (As long as this spell is on the stack, players can't cast spells or activate abilities that aren't mana abilities.)
// You can't lose the game this turn and your opponents can't win the game this turn. Until end of turn, damage that would reduce your life total to less than 1 reduces it to 1 instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ANGELS_GRACE, "Angel's Grace", "{W}")
        .with_keywords(&[Keyword::SplitSecond])
        .spell(
            vec![],
            Effect::grant_player_abilities(vec![
                Ability::Static(StaticAbility::cant_lose_nor_opponents_win()),
                Ability::Static(StaticAbility::Replace {
                    event: ProposedEvent::damage_to_player(Who::You, None, None),
                    instead: Instead::ReducesLifeTotalTo(1),
                }),
            ]),
        )
}
