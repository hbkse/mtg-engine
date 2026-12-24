use crate::ids::SURE_FOOTED_INFILTRATOR;
use mtg_engine_core::ability::{Ability, Cost, DamageRecipient, Restriction, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Sure-Footed Infiltrator: Tap another untapped Rogue you control: This creature can't be blocked this turn.
// Whenever this creature deals combat damage to a player, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SURE_FOOTED_INFILTRATOR,
        "Sure-Footed Infiltrator",
        "{3}{U}",
        &["Merfolk", "Rogue"],
        2,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::tap_matching(
                ObjectFilter::permanent()
                    .you_control()
                    .subtype("Rogue")
                    .other()
                    .tapped(false),
                1,
            )],
            vec![],
            Effect::restrict(Objects::This, Restriction::CantBeBlocked),
        )
        .with_text(
            "Tap another untapped Rogue you control: This creature can't be blocked this turn.",
        ),
    )
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever this creature deals combat damage to a player, draw a card."),
    )
}
