use crate::ids::DEMON_OF_LOATHING;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Flying, Trample},
    Trigger,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Demon of Loathing: Flying, trample
// Whenever this creature deals combat damage to a player, that player sacrifices a creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEMON_OF_LOATHING,
        "Demon of Loathing",
        "{5}{B}{B}",
        &["Demon"],
        7,
        7,
    )
    .with_keywords(&[Flying, Trample])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::Triggering,
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever this creature deals combat damage to a player, that player sacrifices a creature of their choice."),
    )
}
