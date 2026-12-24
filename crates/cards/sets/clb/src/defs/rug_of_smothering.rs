use crate::ids::RUG_OF_SMOTHERING;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Rug of Smothering: Flying
// Whenever a player casts a spell, they lose 1 life for each spell they've cast this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RUG_OF_SMOTHERING, "Rug of Smothering", "{3}", &["Construct"], 1, 3)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::Any, ObjectFilter::spell()),
                vec![],
                Effect::LoseLife {
                    player: PlayerRef::Triggering,
                    amount: Amount::count_this_turn(
                        EventFilter::new(EventKind::SpellCast)
                            .with(EventPredicate::PlayerIs(PlayerRef::Triggering)),
                    ),
                },
            )
            .with_text("Whenever a player casts a spell, they lose 1 life for each spell they've cast this turn."),
        )
}
