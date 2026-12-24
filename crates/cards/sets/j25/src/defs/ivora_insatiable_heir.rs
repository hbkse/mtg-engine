use crate::helpers::*;
use crate::ids::IVORA_INSATIABLE_HEIR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects};

// Ivora, Insatiable Heir: Trample
// When Ivora enters and whenever it deals combat damage to a player, create a Blood token. (It's an artifact with "{1}, {T}, Discard a card, Sacrifice this token: Draw a card.")
// Whenever you discard a card, put a +1/+1 counter on Ivora.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IVORA_INSATIABLE_HEIR,
        "Ivora, Insatiable Heir",
        "{1}{R}",
        &["Vampire", "Warrior"],
        1,
        1,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_enters(),
                Trigger::this_deals_combat_damage_to_player(),
            ]),
            vec![],
            create_blood(Amount::Fixed(1)),
        )
        .with_text("When Ivora enters and whenever it deals combat damage to a player, create a Blood token."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::discards(Who::You),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever you discard a card, put a +1/+1 counter on Ivora."),
    )
}
