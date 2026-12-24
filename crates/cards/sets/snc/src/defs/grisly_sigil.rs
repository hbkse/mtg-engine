use crate::helpers::*;
use crate::ids::GRISLY_SIGIL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{EventRole, FilterZone, ObjectFilter, TargetSpec};

// Grisly Sigil: Casualty 1 (As you cast this spell, you may sacrifice a creature with power 1 or greater. When you do, copy this spell and you may choose a new target for the copy.)
// Choose target creature or planeswalker. If it was dealt noncombat damage this turn, Grisly Sigil deals 3 damage to it and you gain 3 life. Otherwise, Grisly Sigil deals 1 damage to it and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GRISLY_SIGIL, "Grisly Sigil", "{B}")
        .with_ability(Ability::casualty(1))
        .spell(
            vec![TargetSpec::object(creature_or_planeswalker())],
            Effect::if_else(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::in_zone(FilterZone::Any).events_this_turn(
                        EventFilter::new(EventKind::DamageDealt)
                            .with(EventPredicate::Combat(false)),
                        EventRole::Object,
                    ),
                },
                Effect::seq(vec![Effect::damage(3, 0), Effect::gain_life(3)]),
                Effect::seq(vec![Effect::damage(1, 0), Effect::gain_life(1)]),
            ),
        )
}
