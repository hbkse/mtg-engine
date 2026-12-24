use crate::ids::YUAN_TI_MALISON;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Yuan-Ti Malison: This creature can't be blocked as long as it's attacking alone.
// Whenever this creature deals combat damage to a player, venture into the dungeon. (Enter the first room or advance to the next room.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YUAN_TI_MALISON,
        "Yuan-Ti Malison",
        "{1}{U}",
        &["Snake", "Rogue"],
        2,
        1,
    )
    .with_ability(Ability::as_long_as(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::creature().attacking_alone(),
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
            Effect::venture(),
        )
        .with_text(
            "Whenever this creature deals combat damage to a player, venture into the dungeon.",
        ),
    )
}
