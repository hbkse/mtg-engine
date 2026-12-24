use crate::helpers::*;
use crate::ids::ENKIRA_HOSTILE_SCAVENGER;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Enkira, Hostile Scavenger: When Enkira, Hostile Scavenger enters, create two Walker tokens. (They're 2/2 black Zombie creatures.)
// As long as Enkira is equipped, it must be blocked if able.
// Whenever Enkira and at least two Zombies attack, Enkira gains indestructible until end of turn.
//
// The token data has no Walker token, so it's defined here.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ENKIRA_HOSTILE_SCAVENGER, "Enkira, Hostile Scavenger", "{3}{B}{G}", &["Human", "Warrior"], 3, 3)
        .legendary()
        .with_ability(
            Ability::when_enters(Effect::create_tokens(
                CardDefinition::creature_token("Walker", &[Color::Black], &["Zombie"], 2, 2),
                2,
            ))
            .with_text("When Enkira, Hostile Scavenger enters, create two Walker tokens."),
        )
        // Rule 509.1c.
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self().equipped(true),
            restriction: Restriction::must_be_blocked_if_able(),
        }))
        .with_ability(
            Ability::triggered(
                // The Zombies attack alongside Enkira, so they're yours (508.1).
                Trigger::While {
                    trigger: Box::new(Trigger::this_attacks()),
                    condition: control_at_least(ObjectFilter::permanent().subtype("Zombie").attacking().other(), 2),
                },
                vec![],
                Effect::gain_keyword(Objects::This, Keyword::Indestructible),
            )
            .with_text("Whenever Enkira and at least two Zombies attack, Enkira gains indestructible until end of turn."),
        )
}
