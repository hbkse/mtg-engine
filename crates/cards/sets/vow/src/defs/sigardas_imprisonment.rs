use crate::helpers::*;
use crate::ids::SIGARDAS_IMPRISONMENT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Sigarda's Imprisonment: Enchant creature
// Enchanted creature can't attack or block.
// {4}{W}: Exile enchanted creature. Create a Blood token. (It's an artifact with "{1}, {T}, Discard a card, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SIGARDAS_IMPRISONMENT,
        "Sigarda's Imprisonment",
        "{2}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantAttackOrBlock,
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{4}{W}")],
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::Attached),
                Effect::create_tokens(token("vow", token_ids::BLOOD), 1),
            ]),
        )
        .with_text("{4}{W}: Exile enchanted creature. Create a Blood token."),
    )
}
