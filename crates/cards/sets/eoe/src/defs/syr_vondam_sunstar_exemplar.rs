use crate::helpers::*;
use crate::ids::SYR_VONDAM_SUNSTAR_EXEMPLAR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Syr Vondam, Sunstar Exemplar: Vigilance, menace
// Whenever another creature you control dies or is put into exile, put a +1/+1 counter on Syr Vondam and you gain 1 life.
// When Syr Vondam dies or is put into exile while its power is 4 or greater, destroy up to one target nonland permanent.
pub fn card() -> CardDefinition {
    // "Dies or is put into exile" (rules 700.4, 603.6c, 603.10a): a
    // leaves-the-battlefield trigger judged as the permanent last existed.
    let dies_or_exiled = |what: ObjectFilter| {
        Trigger::AnyOf(vec![
            Trigger::dies(what.clone()),
            Trigger::On(EventFilter::leaves_battlefield(what).to(FilterZone::Exile)),
        ])
    };
    CardDefinition::creature(
        SYR_VONDAM_SUNSTAR_EXEMPLAR,
        "Syr Vondam, Sunstar Exemplar",
        "{W}{B}",
        &["Human", "Knight"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance, Keyword::Menace])
    .with_ability(
        Ability::triggered(
            dies_or_exiled(ObjectFilter::creature().you_control().other()),
            vec![],
            Effect::seq(vec![plus_one_counter(Objects::This), Effect::gain_life(1)]),
        )
        .with_text("Whenever another creature you control dies or is put into exile, put a +1/+1 counter on Syr Vondam and you gain 1 life."),
    )
    .with_ability(
        Ability::triggered(
            dies_or_exiled(ObjectFilter::attached_self().min_power(4)),
            vec![TargetSpec::object(nonland_permanent()).optional()],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When Syr Vondam dies or is put into exile while its power is 4 or greater, destroy up to one target nonland permanent."),
    )
}
