use crate::ids::CHAIN_ASSASSINATION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Chain Assassination: Freerunning {1}{B} (You may cast this spell for its freerunning cost if you dealt combat damage to a player this turn with an Assassin or commander.)
// Destroy target creature. If another creature died this turn, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CHAIN_ASSASSINATION, "Chain Assassination", "{2}{B}{B}")
        .with_ability(Ability::freerunning("{1}{B}"))
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)).named("destroyed"),
                // "Another": the target's own death doesn't count.
                Effect::when(
                    Condition::Happened {
                        event: EventFilter::dies(
                            ObjectFilter::creature().other_than(Objects::named("destroyed")),
                        ),
                        window: Window::ThisTurn,
                    },
                    Effect::draw(1),
                ),
            ]),
        )
}
