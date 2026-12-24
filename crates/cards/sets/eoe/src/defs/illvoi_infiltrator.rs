use crate::ids::ILLVOI_INFILTRATOR;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::event::Window;
use mtg_engine_core::target::ObjectFilter;

// Illvoi Infiltrator: This creature can't be blocked if you've cast two or more spells this turn.
// Whenever this creature deals combat damage to a player, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ILLVOI_INFILTRATOR,
        "Illvoi Infiltrator",
        "{2}{U}",
        &["Jellyfish", "Rogue"],
        1,
        3,
    )
    .with_ability(Ability::as_long_as(
        Condition::AmountAtLeast {
            amount: Amount::CountEvents {
                event: EventFilter::cast(Who::You, ObjectFilter::spell()),
                window: Window::ThisTurn,
            },
            n: 2,
        },
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlocked,
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever this creature deals combat damage to a player, draw a card."),
    )
}
