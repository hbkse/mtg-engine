use crate::ids::CALL_OF_THE_FULL_MOON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Call of the Full Moon: Enchant creature
// Enchanted creature gets +3/+2 and has trample. (It can deal excess combat damage to the player or planeswalker it's attacking.)
// At the beginning of each upkeep, if a player cast two or more spells last turn, sacrifice this Aura.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CALL_OF_THE_FULL_MOON,
        "Call of the Full Moon",
        "{1}{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 2))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Trample))
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::Upkeep, Who::Any),
            Condition::ForAnyPlayer {
                players: PlayerRef::EachPlayer,
                condition: Box::new(Condition::AmountAtLeast {
                    amount: Amount::CountEvents {
                        event: EventFilter::new(EventKind::SpellCast)
                            .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                        window: Window::LastTurn,
                    },
                    n: 2,
                }),
            },
            vec![],
            Effect::sacrifice(Objects::This),
        )
        .with_text("At the beginning of each upkeep, if a player cast two or more spells last turn, sacrifice this Aura."),
    )
}
