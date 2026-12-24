use crate::helpers::*;
use crate::ids::SCHEMING_FENCE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Scheming Fence: As this creature enters, you may choose a nonland permanent.
// Activated abilities of the chosen permanent can't be activated.
// This creature has all activated abilities of the chosen permanent except for loyalty abilities. You may spend mana as though it were mana of any color to activate those abilities.
pub fn card() -> CardDefinition {
    let chosen = || ObjectFilter::permanent().remembered_by_source();
    CardDefinition::creature(
        SCHEMING_FENCE,
        "Scheming Fence",
        "{W}{U}",
        &["Human", "Citizen"],
        2,
        3,
    )
    // Rules 614.12a / 607.2.
    .with_ability(Ability::as_enters_may_choose_object(
        nonland_permanent(),
        Effect::Remember(Objects::named("chosen")),
    ))
    .with_ability(Ability::Static(StaticAbility::cant_be_activated(chosen())))
    .with_ability(Ability::Static(
        StaticAbility::has_nonloyalty_abilities_of_with_any_color(chosen()),
    ))
}
