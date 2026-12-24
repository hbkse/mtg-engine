use crate::helpers::*;
use crate::ids::MAGEBANE_LIZARD;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventPredicate, Window};

// Magebane Lizard: Whenever a player casts a noncreature spell, this creature deals damage to that player equal to the number of noncreature spells they've cast this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MAGEBANE_LIZARD, "Magebane Lizard", "{1}{R}", &["Lizard"], 1, 4)
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::Any, noncreature_spell()),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Triggering),
                    amount: Amount::CountEvents {
                        event: EventFilter::cast(Who::Any, noncreature_spell())
                            .with(EventPredicate::PlayerIs(PlayerRef::Triggering)),
                        window: Window::ThisTurn,
                    },
                },
            )
            .with_text("Whenever a player casts a noncreature spell, this creature deals damage to that player equal to the number of noncreature spells they've cast this turn."),
        )
}
