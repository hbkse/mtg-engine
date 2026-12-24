use crate::ids::MEDOMAI_THE_AGELESS;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::ObjectFilter;

// Medomai the Ageless: Flying
// Whenever Medomai deals combat damage to a player, take an extra turn after this one.
// Medomai can't attack during extra turns.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MEDOMAI_THE_AGELESS,
        "Medomai the Ageless",
        "{4}{W}{U}",
        &["Sphinx"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::ExtraTurn {
                player: PlayerRef::Controller,
                rules: vec![],
            },
        )
        .with_text(
            "Whenever Medomai deals combat damage to a player, take an extra turn after this one.",
        ),
    )
    .with_ability(Ability::as_long_as(
        Condition::Happened {
            event: EventFilter::new(EventKind::TurnBegan).with(EventPredicate::ExtraTurn),
            window: Window::ThisTurn,
        },
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantAttack,
        },
    ))
}
