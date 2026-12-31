use crate::helpers::*;
use crate::ids::DARK_LEO_SHREDDER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Dark Leo & Shredder: Sneak {W}{B}
// Attacking Ninjas you control have deathtouch.
// Whenever Dark Leo & Shredder deal combat damage to a player, create a 1/1 black Ninja creature token. Then if you control five or more Ninjas, that player loses half their life, rounded up.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DARK_LEO_SHREDDER,
        "Dark Leo & Shredder",
        "{W}{B}",
        &["Mutant", "Ninja", "Turtle", "Human"],
        1,
        3,
    )
    .legendary()
    .with_ability(Ability::sneak("{W}{B}"))
    .with_ability(Ability::grant(
        ObjectFilter::permanent().you_control().attacking().subtype("Ninja"),
        Keyword::Deathtouch,
    ))
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("tmt", token_ids::NINJA_1_1_BLACK), 1),
                Effect::when(
                    control_at_least(ObjectFilter::permanent().subtype("Ninja"), 5),
                    Effect::LoseLife {
                        player: PlayerRef::Triggering,
                        amount: Amount::Half {
                            of: Box::new(Amount::LifeOf(PlayerRef::Triggering)),
                            round_up: true,
                        },
                    },
                ),
            ]),
        )
        .with_text("Whenever Dark Leo & Shredder deal combat damage to a player, create a 1/1 black Ninja creature token. Then if you control five or more Ninjas, that player loses half their life, rounded up."),
    )
}
