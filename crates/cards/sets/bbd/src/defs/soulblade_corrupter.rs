use crate::ids::SOULBLADE_CORRUPTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Soulblade Corrupter: Partner with Soulblade Renewer (When this creature enters, target player may put Soulblade Renewer into their hand from their library, then shuffle.)
// Deathtouch
// Whenever a creature with a +1/+1 counter on it attacks one of your opponents, that creature gains deathtouch until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOULBLADE_CORRUPTER,
        "Soulblade Corrupter",
        "{4}{B}",
        &["Human", "Warrior"],
        3,
        3,
    )
    // Rule 702.124j.
    .partner_with("Soulblade Renewer")
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(
            // Not one that attacks a planeswalker or a battle.
            Trigger::On(
                EventFilter::new(EventKind::Attacked)
                    .object(ObjectFilter::creature().with_counter(CounterKind::PlusOnePlusOne))
                    .with(EventPredicate::ObjectAttackedPlayer(
                        PlayerRef::EachOpponent,
                    )),
            ),
            vec![],
            Effect::gain_keyword(Objects::Triggering, Keyword::Deathtouch),
        )
        .with_text("Whenever a creature with a +1/+1 counter on it attacks one of your opponents, that creature gains deathtouch until end of turn."),
    )
}
