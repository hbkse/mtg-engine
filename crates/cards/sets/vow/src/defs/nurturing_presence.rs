use crate::helpers::*;
use crate::ids::NURTURING_PRESENCE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Nurturing Presence: Enchant creature
// Enchanted creature has "Whenever a creature you control enters, this creature gets +1/+1 until end of turn."
// When this Aura enters, create a 1/1 white Spirit creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::aura(NURTURING_PRESENCE, "Nurturing Presence", "{1}{W}", ObjectFilter::creature())
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::triggered(
                    Trigger::enters(creatures_you_control()),
                    vec![],
                    Effect::pump_self(1, 1),
                )
                .with_text("Whenever a creature you control enters, this creature gets +1/+1 until end of turn."),
            ),
        }))
        .with_ability(
            Ability::when_enters(Effect::create_tokens(
                token("vow", token_ids::SPIRIT_1_1_WHITE_FLYING),
                1,
            ))
            .with_text("When this Aura enters, create a 1/1 white Spirit creature token with flying."),
        )
}
