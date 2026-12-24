use crate::helpers::*;
use crate::ids::WICKED_AKUBA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::event::EventKind;
use mtg_engine_core::event::EventPredicate;
use mtg_engine_core::event::Window;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Wicked Akuba: {B}: Target player dealt damage by this creature this turn loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WICKED_AKUBA, "Wicked Akuba", "{B}{B}", &["Spirit"], 2, 2)
        .with_ability(
            Ability::activated(
                vec![mana("{B}")],
                vec![TargetSpec::player_who(Condition::Happened {
                    event: EventFilter::new(EventKind::DamageDealt)
                        .source(ObjectFilter::attached_self())
                        .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                    window: Window::ThisTurn,
                })],
                lose(1, PlayerRef::Target(0)),
            )
            .with_text("{B}: Target player dealt damage by this creature this turn loses 1 life."),
        )
}
