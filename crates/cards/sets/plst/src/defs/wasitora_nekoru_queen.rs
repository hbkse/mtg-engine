use crate::helpers::*;
use crate::ids::WASITORA_NEKORU_QUEEN;
use crate::token_ids::CAT_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Wasitora, Nekoru Queen: Flying, trample
// Whenever Wasitora deals combat damage to a player, that player sacrifices a creature of their choice. If the player can't, you create a 3/3 black, red, and green Cat Dragon creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WASITORA_NEKORU_QUEEN,
        "Wasitora, Nekoru Queen",
        "{2}{B}{R}{G}",
        &["Cat", "Dragon"],
        5,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                sacrifices(PlayerRef::Triggering, ObjectFilter::creature(), 1).named("sacrificed"),
                // They must if they can: nothing sacrificed is "can't".
                Effect::when(
                    Condition::AmountEquals {
                        amount: Amount::named("sacrificed"),
                        n: 0,
                    },
                    Effect::create_tokens(token("c17", CAT_DRAGON), 1),
                ),
            ]),
        )
        .with_text("Whenever Wasitora deals combat damage to a player, that player sacrifices a creature of their choice. If the player can't, you create a 3/3 black, red, and green Cat Dragon creature token with flying."),
    )
}
