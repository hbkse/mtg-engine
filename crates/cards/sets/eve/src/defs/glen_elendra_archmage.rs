use crate::helpers::*;
use crate::ids::GLEN_ELENDRA_ARCHMAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Glen Elendra Archmage: Flying
// {U}, Sacrifice this creature: Counter target noncreature spell.
// Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLEN_ELENDRA_ARCHMAGE,
        "Glen Elendra Archmage",
        "{3}{U}",
        &["Faerie", "Wizard"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{U}"), Cost::SacrificeThis],
            vec![TargetSpec::noncreature_spell()],
            Effect::counter(0),
        )
        .with_text("{U}, Sacrifice this creature: Counter target noncreature spell."),
    )
    .with_ability(Ability::persist())
}
