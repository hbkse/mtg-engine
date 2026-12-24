use crate::ids::PARALLAX_NEXUS;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Parallax Nexus: Fading 5 (This enchantment enters with five fade counters on it. At the beginning of your upkeep, remove a fade counter from it. If you can't, sacrifice it.)
// Remove a fade counter from this enchantment: Target opponent exiles a card from their hand. Activate only as a sorcery.
// When this enchantment leaves the battlefield, each player returns to their hand all cards they own exiled with it.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PARALLAX_NEXUS, "Parallax Nexus", "{2}{B}")
        .fading(5)
        .with_ability(
            Ability::activated(
                vec![Cost::RemoveCounters {
                    counter: CounterKind::fade(),
                    count: 1,
                }],
                vec![TargetSpec::opponent()],
                // The opponent chooses (ruling).
                Effect::ChooseCards {
                    chooser: PlayerRef::Target(0),
                    from: CardSource::HandOf(PlayerRef::Target(0)),
                    filter: ObjectFilter::card_in_hand(),
                    min: 1,
                    max: 1,
                    destination: CardDestination::ExileWithSource,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            )
            .activate_only_as_sorcery()
            .with_text("Remove a fade counter from this enchantment: Target opponent exiles a card from their hand. Activate only as a sorcery."),
        )
        // Rule 607.2a: linked to the ability above.
        .with_ability(
            Ability::triggered(
                Trigger::this_leaves(),
                vec![],
                Effect::ReturnToHand(Objects::ExiledWithThis),
            )
            .with_text("When this enchantment leaves the battlefield, each player returns to their hand all cards they own exiled with it."),
        )
}
