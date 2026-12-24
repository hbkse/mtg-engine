use crate::ids::ORDER_CHAOS;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Order // Chaos
// Order ({3}{W}, Instant): Exile target attacking creature.
// Chaos ({2}{R}, Instant): Creatures can't block this turn.
pub fn card() -> CardDefinition {
    let id = ORDER_CHAOS;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Order", "{3}{W}").spell(
            vec![TargetSpec::object(ObjectFilter::creature().attacking())],
            Effect::exile(Objects::Target(0)),
        ),
        CardDefinition::instant(id, "Chaos", "{2}{R}").spell(
            vec![],
            // Rule 611.2c: a rules change for the turn, covering creatures
            // that arrive later.
            Effect::GrantPlayerAbilities {
                about: None,
                player: PlayerRef::Controller,
                abilities: vec![Ability::Static(StaticAbility::Restriction {
                    filter: ObjectFilter::creature(),
                    restriction: Restriction::CantBlock,
                })],
            },
        ),
    )
}
