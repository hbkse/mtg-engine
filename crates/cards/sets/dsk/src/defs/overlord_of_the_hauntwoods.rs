use crate::helpers::*;
use crate::ids::OVERLORD_OF_THE_HAUNTWOODS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Overlord of the Hauntwoods: Impending 4—{1}{G}{G} (If you cast this spell for its impending cost, it enters with four time counters and isn't a creature until the last is removed. At the beginning of your end step, remove a time counter from it.)
// Whenever this permanent enters or attacks, create a tapped colorless land token named Everywhere that is every basic land type.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OVERLORD_OF_THE_HAUNTWOODS,
        "Overlord of the Hauntwoods",
        "{3}{G}{G}",
        &["Avatar", "Horror"],
        6,
        5,
    )
    .also_type(CardType::Enchantment)
    .impending(4, "{1}{G}{G}")
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("dsk", token_ids::EVERYWHERE)),
                count: Amount::Fixed(1),
                tapped: true,
                counters: vec![],
                attached_to: None,
            },
        )
        .with_text("Whenever this permanent enters or attacks, create a tapped colorless land token named Everywhere that is every basic land type."),
    )
}
