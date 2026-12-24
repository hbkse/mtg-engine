use crate::helpers::*;
use crate::ids::LICH_LORD_OF_UNX;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lich Lord of Unx: {U}{B}, {T}: Create a 1/1 blue and black Zombie Wizard creature token.
// {U}{U}{B}{B}: Target player loses X life and mills X cards, where X is the number of Zombies you control.
pub fn card() -> CardDefinition {
    // Counted as it resolves.
    let zombies = || count(ObjectFilter::permanent().subtype("Zombie").you_control());
    CardDefinition::creature(
        LICH_LORD_OF_UNX,
        "Lich Lord of Unx",
        "{1}{U}{B}",
        &["Zombie", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}{B}"), Cost::Tap],
            vec![],
            Effect::create_tokens(token("arb", token_ids::ZOMBIE_WIZARD), 1),
        )
        .with_text("{U}{B}, {T}: Create a 1/1 blue and black Zombie Wizard creature token."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}{U}{B}{B}")],
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::LoseLife {
                    player: PlayerRef::Target(0),
                    amount: zombies(),
                },
                Effect::Mill {
                    player: PlayerRef::Target(0),
                    count: zombies(),
                },
            ]),
        )
        .with_text("{U}{U}{B}{B}: Target player loses X life and mills X cards, where X is the number of Zombies you control."),
    )
}
