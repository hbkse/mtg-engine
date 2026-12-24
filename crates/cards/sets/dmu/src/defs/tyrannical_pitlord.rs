use crate::helpers::*;
use crate::ids::TYRANNICAL_PITLORD;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Flying, Trample},
    StaticAbility, Trigger,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Tyrannical Pitlord: Flying, trample
// As this creature enters, choose another creature you control.
// The chosen creature gets +3/+3 and has flying.
// When this creature leaves the battlefield, sacrifice the chosen creature.
pub fn card() -> CardDefinition {
    let chosen = || ObjectFilter::creature().remembered_by_source();
    CardDefinition::creature(
        TYRANNICAL_PITLORD,
        "Tyrannical Pitlord",
        "{4}{B}{B}",
        &["Demon"],
        6,
        6,
    )
    .with_keywords(&[Flying, Trample])
    // Rules 614.12a / 607.2: chosen as it enters, remembered for the
    // linked abilities below.
    .with_ability(Ability::as_enters_choose_object(
        creatures_you_control().other(),
        Some(Effect::Remember(Objects::named("chosen"))),
    ))
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: chosen(),
        power: Amount::Fixed(3),
        toughness: Amount::Fixed(3),
    }))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: chosen(),
        ability: Box::new(Ability::Keyword(Flying)),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_leaves(),
            vec![],
            Effect::sacrifice(Objects::Matching(
                ObjectFilter::permanent().remembered_by_source(),
            )),
        )
        .with_text("When this creature leaves the battlefield, sacrifice the chosen creature."),
    )
}
