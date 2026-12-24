use crate::helpers::*;
use crate::ids::ARCHIVE_TRAP;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::event::EventKind;
use mtg_engine_core::event::EventPredicate;
use mtg_engine_core::event::Window;
use mtg_engine_core::target::*;

// Archive Trap: If an opponent searched their library this turn, you may pay {0} rather than pay this spell's mana cost.
// Target opponent mills thirteen cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ARCHIVE_TRAP, "Archive Trap", "{3}{U}{U}")
        .with_subtypes(&["Trap"])
        .with_ability(Ability::AlternativeCost {
            cost: cost("{0}"),
            condition: Some(Condition::Happened {
                event: EventFilter::new(EventKind::Searched)
                    .by(Who::Opponent)
                    .with(EventPredicate::OwnLibrary),
                window: Window::ThisTurn,
            }),
            additional: vec![],
            spend_only_mana_from: None,
        })
        .spell(
            vec![TargetSpec::opponent()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(13),
            },
        )
}
