use crate::ids::AZORIUS_GUILDMAGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::{ControllerFilter, TargetFilter, TargetSpec};

// Azorius Guildmage: {2}{W}: Tap target creature.
// {2}{U}: Counter target activated ability. (Mana abilities can't be targeted.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AZORIUS_GUILDMAGE,
        "Azorius Guildmage",
        "{W/U}{W/U}",
        &["Vedalken", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{2}{W}").unwrap())],
            vec![TargetSpec::creature()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{2}{W}: Tap target creature."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{2}{U}").unwrap())],
            // Rule 115.1d: an activated ability on the stack.
            vec![TargetSpec::with_filter(
                TargetFilter::stack_ability(ControllerFilter::Any).activated_only(),
            )],
            Effect::counter(0),
        )
        .with_text("{2}{U}: Counter target activated ability."),
    )
}
