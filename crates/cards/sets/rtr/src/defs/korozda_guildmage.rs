use crate::helpers::*;
use crate::ids::KOROZDA_GUILDMAGE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::TargetSpec;

// Korozda Guildmage: {1}{B}{G}: Target creature gets +1/+1 and gains intimidate until end of turn. (It can't be blocked except by artifact creatures and/or creatures that share a color with it.)
// {2}{B}{G}, Sacrifice a nontoken creature: Create X 1/1 green Saproling creature tokens, where X is the sacrificed creature's toughness.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KOROZDA_GUILDMAGE,
        "Korozda Guildmage",
        "{B}{G}",
        &["Elf", "Shaman"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{B}{G}")],
            vec![TargetSpec::creature()],
            pump_and_grant(0, 1, 1, Keyword::Intimidate),
        )
        .with_text("{1}{B}{G}: Target creature gets +1/+1 and gains intimidate until end of turn. (It can't be blocked except by artifact creatures and/or creatures that share a color with it.)"),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}{B}{G}"),
                Cost::SacrificeMatching(creatures_you_control().token(false)),
            ],
            vec![],
            // Rule 608.2h: the toughness as the creature last existed.
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("rtr", token_ids::SAPROLING),
                Amount::Quantity {
                    of: Objects::PaidForCost,
                    what: Quantity::Toughness,
                },
            ),
        )
        .with_text("{2}{B}{G}, Sacrifice a nontoken creature: Create X 1/1 green Saproling creature tokens, where X is the sacrificed creature's toughness."),
    )
}
