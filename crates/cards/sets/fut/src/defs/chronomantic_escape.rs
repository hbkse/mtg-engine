use crate::ids::CHRONOMANTIC_ESCAPE;
use mtg_engine_core::ability::{Restriction, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Chronomantic Escape: Until your next turn, creatures can't attack you. Exile Chronomantic Escape with three time counters on it.
// Suspend 3—{2}{W} (Rather than cast this card from your hand, you may pay {2}{W} and exile it with three time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CHRONOMANTIC_ESCAPE, "Chronomantic Escape", "{4}{W}{W}")
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::UntilYourNextTurn(Box::new(Effect::player_gets(
                    PlayerRef::Controller,
                    StaticAbility::Restriction {
                        filter: ObjectFilter::creature(),
                        restriction: Restriction::cant_attack_player(Who::You),
                    },
                ))),
                Effect::exile_with_time_counters(Objects::This, 3),
            ]),
        )
        .suspend(3, "{2}{W}")
}
