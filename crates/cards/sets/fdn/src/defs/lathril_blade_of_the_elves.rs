use crate::helpers::*;
use crate::ids::LATHRIL_BLADE_OF_THE_ELVES;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Lathril, Blade of the Elves: Menace. Whenever Lathril deals combat damage to a player, create that many 1/1 green Elf Warrior creature tokens. {T}, Tap ten untapped Elves you control: Each opponent loses 10 life and you gain 10 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LATHRIL_BLADE_OF_THE_ELVES,
        "Lathril, Blade of the Elves",
        "{2}{B}{G}",
        &["Elf", "Noble"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Menace])
    .with_ability(Ability::triggered(
        Trigger::this_deals_combat_damage_to_player(),
        vec![],
        Effect::CreateTokens {
            player: PlayerRef::Controller,
            token: Box::new(token("fdn", token_ids::ELF_WARRIOR_1_1_GREEN)),
            count: Amount::EventAmount,
            tapped: false,
            counters: vec![],
            attached_to: None,
        },
    ).with_text("Whenever Lathril deals combat damage to a player, create that many 1/1 green Elf Warrior creature tokens."))
    .with_ability(Ability::activated(
        vec![
            Cost::Tap,
            Cost::tap_matching(ObjectFilter::permanent()
                    .subtype("Elf")
                    .you_control()
                    .tapped(false), 10),
        ],
        vec![],
        Effect::seq(vec![
            Effect::LoseLife {
                player: PlayerRef::EachOpponent,
                amount: Amount::Fixed(10),
            },
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(10),
            },
        ]),
    ).with_text("{T}, Tap ten untapped Elves you control: Each opponent loses 10 life and you gain 10 life."))
}
