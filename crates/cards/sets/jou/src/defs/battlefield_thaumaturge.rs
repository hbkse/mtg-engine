use crate::helpers::*;
use crate::ids::BATTLEFIELD_THAUMATURGE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Battlefield Thaumaturge: Each instant and sorcery spell you cast costs {1} less to cast for each creature it targets.
// Heroic — Whenever you cast a spell that targets this creature, this creature gains hexproof until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BATTLEFIELD_THAUMATURGE,
        "Battlefield Thaumaturge",
        "{1}{U}",
        &["Human", "Wizard"],
        2,
        1,
    )
    // Rules 601.2f / 118.7a: counted with the spell's chosen targets,
    // reducing generic mana only, after increases such as strive.
    .with_ability(Ability::Static(StaticAbility::CostReductionBy {
        spells: instant_or_sorcery_spell(),
        amount: count(ObjectFilter::creature().among_targets()),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().targeting_source()),
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Hexproof),
        )
        .with_text("Heroic — Whenever you cast a spell that targets this creature, this creature gains hexproof until end of turn."),
    )
}
