use crate::ids::ARASHIN_WAR_BEAST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::*;

// Arashin War Beast: Whenever this creature deals combat damage to one or more blocking creatures, manifest the top card of your library. (Put it onto the battlefield face down as a 2/2 creature. Turn it face up any time for its mana cost if it's a creature card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ARASHIN_WAR_BEAST, "Arashin War Beast", "{5}{G}{G}", &["Beast"], 6, 6)
    .with_ability(
        Ability::triggered(
            // Rule 603.2c: once for the creatures dealt damage together.
            Trigger::OneOrMore(
                EventFilter::new(EventKind::DamageDealt)
                    .source(ObjectFilter::attached_self())
                    .with(EventPredicate::Combat(true))
                    .object(ObjectFilter::creature().blocking(ObjectFilter::attached_self())),
            ),
            vec![],
            Effect::manifest_top(1),
        )
        .with_text("Whenever this creature deals combat damage to one or more blocking creatures, manifest the top card of your library."),
    )
}
