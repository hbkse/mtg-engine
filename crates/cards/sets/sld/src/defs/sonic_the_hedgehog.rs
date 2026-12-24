use crate::helpers::*;
use crate::ids::SONIC_THE_HEDGEHOG;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sonic the Hedgehog: Haste
// Gotta Go Fast — Whenever Sonic the Hedgehog attacks, put a +1/+1 counter on each creature you control with flash or haste.
// Whenever a creature you control with flash or haste is dealt damage, create a tapped Treasure token.
pub fn card() -> CardDefinition {
    let quick = || {
        ObjectFilter::creature().any_of(vec![
            creatures_you_control().with_keyword(Keyword::Flash),
            creatures_you_control().with_keyword(Keyword::Haste),
        ])
    };
    CardDefinition::creature(SONIC_THE_HEDGEHOG, "Sonic the Hedgehog", "{1}{U}{R}{W}", &["Hedgehog", "Warrior"], 2, 4)
        .legendary()
        .with_keywords(&[Keyword::Haste])
        .with_ability(
            Ability::when_attacks(plus_counter(Objects::Matching(quick())))
                .with_text("Gotta Go Fast — Whenever Sonic the Hedgehog attacks, put a +1/+1 counter on each creature you control with flash or haste."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::dealt_damage(quick()),
                vec![],
                Effect::create_tokens(token("snc", token_ids::TREASURE), 1).tapped(),
            )
            .with_text("Whenever a creature you control with flash or haste is dealt damage, create a tapped Treasure token."),
        )
}
