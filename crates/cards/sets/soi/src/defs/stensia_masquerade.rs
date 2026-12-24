use crate::helpers::*;
use crate::ids::STENSIA_MASQUERADE;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Stensia Masquerade: Attacking creatures you control have first strike.
// Whenever a Vampire you control deals combat damage to a player, put a +1/+1 counter on it.
// Madness {2}{R} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(STENSIA_MASQUERADE, "Stensia Masquerade", "{2}{R}")
        .with_ability(Ability::grant(
            creatures_you_control().attacking(),
            Keyword::FirstStrike,
        ))
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::permanent().subtype("Vampire").you_control(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                plus_one(Objects::Triggering, 1),
            )
            .with_text("Whenever a Vampire you control deals combat damage to a player, put a +1/+1 counter on it."),
        )
        .with_ability(Ability::madness("{2}{R}"))
}
