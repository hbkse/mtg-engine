use crate::helpers::*;
use crate::ids::PROSPEROUS_THIEF;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Prosperous Thief: Ninjutsu {1}{U} ({1}{U}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)
// Whenever one or more Ninja or Rogue creatures you control deal combat damage to a player, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PROSPEROUS_THIEF,
        "Prosperous Thief",
        "{2}{U}",
        &["Human", "Ninja"],
        3,
        2,
    )
    .with_ability(Ability::ninjutsu("{1}{U}"))
    .with_ability(
        Ability::triggered(
            // Rule 603.2c: once per combat damage step.
            Trigger::OneOrMore(
                EventFilter::new(EventKind::DamageDealt)
                    .source(
                        ObjectFilter::creature()
                            .subtype("Ninja")
                            .subtype("Rogue")
                            .you_control(),
                    )
                    .by(Who::Any)
                    .with(EventPredicate::Combat(true)),
            ),
            vec![],
            Effect::create_tokens(token("neo", token_ids::TREASURE), 1),
        )
        .with_text("Whenever one or more Ninja or Rogue creatures you control deal combat damage to a player, create a Treasure token. (It's an artifact with \"{T}, Sacrifice this token: Add one mana of any color.\")"),
    )
}
