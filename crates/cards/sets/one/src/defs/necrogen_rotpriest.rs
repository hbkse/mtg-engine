use crate::helpers::*;
use crate::ids::NECROGEN_ROTPRIEST;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::TargetSpec;

// Necrogen Rotpriest: Toxic 2 (Players dealt combat damage by this creature also get two poison counters.)
// Whenever a creature you control with toxic deals combat damage to a player, that player gets an additional poison counter.
// {1}{B}{G}: Target creature you control with toxic gains deathtouch until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NECROGEN_ROTPRIEST,
        "Necrogen Rotpriest",
        "{2}{B}{G}",
        &["Phyrexian", "Zombie", "Cleric"],
        1,
        5,
    )
    .with_ability(Ability::toxic(2))
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::DamageDealt)
                    .source(creatures_you_control().with_toxic())
                    .with(EventPredicate::Combat(true))
                    .by(Who::Any),
            ),
            vec![],
            Effect::poison_counters(PlayerRef::Triggering, 1),
        )
        .with_text("Whenever a creature you control with toxic deals combat damage to a player, that player gets an additional poison counter."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{B}{G}")],
            vec![TargetSpec::object(creatures_you_control().with_toxic())],
            Effect::gain_keyword(Objects::Target(0), Keyword::Deathtouch),
        )
        .with_text("{1}{B}{G}: Target creature you control with toxic gains deathtouch until end of turn."),
    )
}
