use crate::helpers::*;
use crate::ids::GUNNER_CONSCRIPT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Gunner Conscript: Trample
// This creature gets +1/+1 for each Aura and Equipment attached to it.
// When this creature dies, if it was enchanted, create a Junk token.
// When this creature dies, if it was equipped, create a Junk token.
pub fn card() -> CardDefinition {
    let attached = || {
        count(
            ObjectFilter::permanent()
                .subtype("Aura")
                .subtype("Equipment")
                .attached_to_this(),
        )
    };
    CardDefinition::creature(
        GUNNER_CONSCRIPT,
        "Gunner Conscript",
        "{1}{G}",
        &["Human", "Mercenary"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: attached(),
        toughness: attached(),
    }))
    // Rule 603.10a: judged as it last existed on the battlefield.
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached_self().enchanted(true)),
            vec![],
            Effect::create_tokens(token("pip", token_ids::JUNK), 1),
        )
        .with_text("When this creature dies, if it was enchanted, create a Junk token."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached_self().equipped(true)),
            vec![],
            Effect::create_tokens(token("pip", token_ids::JUNK), 1),
        )
        .with_text("When this creature dies, if it was equipped, create a Junk token."),
    )
}
