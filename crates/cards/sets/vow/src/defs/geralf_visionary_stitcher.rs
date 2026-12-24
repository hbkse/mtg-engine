use crate::helpers::*;
use crate::ids::GERALF_VISIONARY_STITCHER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Flying, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Geralf, Visionary Stitcher: Zombies you control have flying.
// {U}, {T}, Sacrifice another nontoken creature: Create an X/X blue Zombie creature token, where X is the sacrificed creature's toughness.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GERALF_VISIONARY_STITCHER,
        "Geralf, Visionary Stitcher",
        "{2}{U}",
        &["Human", "Wizard"],
        1,
        4,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::permanent().subtype("Zombie").you_control(),
        ability: Box::new(Ability::Keyword(Flying)),
    }))
    .with_ability(
        Ability::activated(
            vec![
                mana("{U}"),
                Cost::Tap,
                Cost::SacrificeMatching(creatures_you_control().other().token(false)),
            ],
            vec![],
            // Rule 608.2h: the sacrificed creature's toughness as it last existed.
            Effect::sized_tokens(
                token("vow", token_ids::ZOMBIE_X_X_BLUE),
                Amount::Fixed(1),
                Amount::Quantity {
                    of: Objects::PaidForCost,
                    what: Quantity::Toughness,
                },
            ),
        )
        .with_text("{U}, {T}, Sacrifice another nontoken creature: Create an X/X blue Zombie creature token, where X is the sacrificed creature's toughness."),
    )
}
