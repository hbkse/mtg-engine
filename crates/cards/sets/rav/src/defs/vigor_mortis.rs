use crate::helpers::*;
use crate::ids::VIGOR_MORTIS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Vigor Mortis: Return target creature card from your graveyard to the battlefield. If {G} was spent to cast this spell, that creature enters with an additional +1/+1 counter on it.
pub fn card() -> CardDefinition {
    let back = |counters: Vec<(CounterKind, i32)>| Effect::PutOntoBattlefield {
        what: Objects::Target(0),
        owner_controls: false,
        tapped: false,
        counters: counters
            .into_iter()
            .map(|(k, n)| (k, mtg_engine_core::effect::Amount::Fixed(n)))
            .collect(),
        under: None,
        attached_to: None,
    };
    CardDefinition::sorcery(VIGOR_MORTIS, "Vigor Mortis", "{2}{B}{B}").spell(
        vec![TargetSpec::object(creature_card_in_your_graveyard())],
        Effect::if_else(
            spent(ManaType::Green),
            back(vec![(CounterKind::PlusOnePlusOne, 1)]),
            back(vec![]),
        ),
    )
}
