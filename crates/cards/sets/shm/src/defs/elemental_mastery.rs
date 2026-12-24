use crate::helpers::*;
use crate::ids::ELEMENTAL_MASTERY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Elemental Mastery: Enchant creature
// Enchanted creature has "{T}: Create X 1/1 red Elemental creature tokens with haste, where X is this creature's power. Exile them at the beginning of the next end step."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ELEMENTAL_MASTERY,
        "Elemental Mastery",
        "{3}{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                Effect::seq(vec![
                    Effect::create_tokens_for(
                        PlayerRef::Controller,
                        token("shm", token_ids::ELEMENTAL_1_1_RED_HASTE),
                        Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Power,
                        },
                    ).named("created"),
                    // Rule 603.7c: the tokens the previous instruction made.
                    at_next_end_step(Effect::exile(Objects::named("created"))),
                ]),
            )
            .with_text("{T}: Create X 1/1 red Elemental creature tokens with haste, where X is this creature's power. Exile them at the beginning of the next end step."),
        ),
    }))
}
