use crate::helpers::*;
use crate::ids::DUCHESS_WAYWARD_TAVERNKEEP;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Duchess, Wayward Tavernkeep: Hunters for Hire — Whenever a creature you control deals combat damage to a player, put a quest counter on it.
// {1}, Remove a quest counter from a permanent you control: Create a Junk token. (It's an artifact with "{T}, Sacrifice this token: Exile the top card of your library. You may play that card this turn. Activate only as a sorcery.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(DUCHESS_WAYWARD_TAVERNKEEP, "Duchess, Wayward Tavernkeep", "{3}{R}", &["Human", "Citizen"], 4, 3)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    creatures_you_control(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                put_counters(Objects::Triggering, named("quest"), 1),
            )
            .with_text("Hunters for Hire — Whenever a creature you control deals combat damage to a player, put a quest counter on it."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}"),
                    Cost::RemoveCountersFrom {
                        from: ObjectFilter::permanent().you_control(),
                        counter: Some(named("quest")),
                        count: Amount::Fixed(1),
                        one_object: false,
                    },
                ],
                vec![],
                Effect::create_tokens(token("pip", token_ids::JUNK), 1),
            )
            .with_text("{1}, Remove a quest counter from a permanent you control: Create a Junk token. (It's an artifact with \"{T}, Sacrifice this token: Exile the top card of your library. You may play that card this turn. Activate only as a sorcery.\")"),
        )
}
