use crate::helpers::*;
use crate::ids::MISTFORM_MUTANT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mistform Mutant: {1}{U}: Choose a creature type other than Wall. Target creature becomes that type until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MISTFORM_MUTANT,
        "Mistform Mutant",
        "{4}{U}{U}",
        &["Illusion", "Mutant"],
        3,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{U}")],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::choose_creature_type_other_than(&["Wall"]),
                become_the_chosen_type(Objects::Target(0)),
            ]),
        )
        .with_text("{1}{U}: Choose a creature type other than Wall. Target creature becomes that type until end of turn."),
    )
}
