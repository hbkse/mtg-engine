use crate::ids::SHADOW_STINGER;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Shadow Stinger: Tap another untapped Rogue you control: This creature gains deathtouch until end of turn.
// Whenever this creature deals combat damage to a player, that player mills three cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHADOW_STINGER,
        "Shadow Stinger",
        "{2}{B}",
        &["Vampire", "Rogue"],
        1,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::tap_matching(ObjectFilter::permanent().you_control().subtype("Rogue").other().tapped(false), 1)],
            vec![],
            Effect::gain_keyword(Objects::This, Deathtouch),
        )
        .with_text("Tap another untapped Rogue you control: This creature gains deathtouch until end of turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::Mill {
                player: PlayerRef::Triggering,
                count: Amount::Fixed(3),
            },
        )
        .with_text("Whenever this creature deals combat damage to a player, that player mills three cards."),
    )
}
