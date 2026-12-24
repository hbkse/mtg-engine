use crate::helpers::*;
use crate::ids::UNEASY_ALLIANCE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

// Uneasy Alliance: Enchant creature
// Enchanted creature can't attack or block.
// {5}, Sacrifice this Aura: Exile enchanted creature. You create a 1/1 black Ninja creature token. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        UNEASY_ALLIANCE,
        "Uneasy Alliance",
        "{1}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantAttackOrBlock,
    }))
    .with_ability(
        Ability::activated_sorcery(
            vec![
                Cost::Mana(ManaCost::parse("{5}").unwrap()),
                Cost::SacrificeThis,
            ],
            vec![],
            Effect::Sequence(vec![
                Effect::Exile {
                    what: Objects::Attached,
                    until_source_leaves: false,
                },
                Effect::create_tokens(token("tmt", token_ids::NINJA_1_1_BLACK), 1),
            ]),
        )
        .with_text("{5}, Sacrifice this Aura: Exile enchanted creature. You create a 1/1 black Ninja creature token. Activate only as a sorcery."),
    )
}
