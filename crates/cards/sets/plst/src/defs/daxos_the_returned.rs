use crate::helpers::*;
use crate::ids::DAXOS_THE_RETURNED;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Daxos the Returned: Whenever you cast an enchantment spell, you get an experience counter.
// {1}{W}{B}: Create a white and black Spirit enchantment creature token. It has "This creature's power and toughness are each equal to the number of experience counters you have."
pub fn card() -> CardDefinition {
    CardDefinition::creature(DAXOS_THE_RETURNED, "Daxos the Returned", "{1}{W}{B}", &["Zombie", "Soldier"], 2, 2)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell().with_type(CardType::Enchantment)),
                vec![],
                Effect::experience(PlayerRef::Controller, 1),
            )
            .with_text("Whenever you cast an enchantment spell, you get an experience counter."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}{W}{B}")],
                vec![],
                Effect::create_tokens(token("c15", token_ids::SPIRIT_X_X_WHITE_BLACK), 1),
            )
            .with_text("{1}{W}{B}: Create a white and black Spirit enchantment creature token. It has \"This creature's power and toughness are each equal to the number of experience counters you have.\""),
        )
}
