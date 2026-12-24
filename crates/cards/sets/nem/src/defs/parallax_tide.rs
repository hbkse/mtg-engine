use crate::ids::PARALLAX_TIDE;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Parallax Tide: Fading 5 (This enchantment enters with five fade counters on it. At the beginning of your upkeep, remove a fade counter from it. If you can't, sacrifice it.)
// Remove a fade counter from this enchantment: Exile target land.
// When this enchantment leaves the battlefield, each player returns to the battlefield all cards they own exiled with it.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PARALLAX_TIDE, "Parallax Tide", "{2}{U}{U}")
        .fading(5)
        .with_ability(
            Ability::activated(
                vec![Cost::RemoveCounters {
                    counter: CounterKind::fade(),
                    count: 1,
                }],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Land),
                )],
                Effect::ExileWithSource(Objects::Target(0)),
            )
            .with_text("Remove a fade counter from this enchantment: Exile target land."),
        )
        // Rule 607.2a: linked to the ability above.
        .with_ability(
            Ability::triggered(
                Trigger::this_leaves(),
                vec![],
                // Rule 608.2c: each player puts their own.
Effect::performed_by(PlayerRef::EachPlayer, Effect::PutOntoBattlefield {
                    what: Objects::ExiledWithThis,
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                }),
            )
            .with_text("When this enchantment leaves the battlefield, each player returns to the battlefield all cards they own exiled with it."),
        )
}
