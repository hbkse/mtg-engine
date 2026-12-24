use crate::helpers::*;
use crate::ids::FROSTWIND_INVOKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Frostwind Invoker: Flying
// {8}: Creatures you control gain flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FROSTWIND_INVOKER,
        "Frostwind Invoker",
        "{4}{U}",
        &["Merfolk", "Wizard"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{8}")],
            vec![],
            Effect::gain_ability(
                Objects::Matching(creatures_you_control()),
                Ability::Keyword(Keyword::Flying),
            ),
        )
        .with_text("{8}: Creatures you control gain flying until end of turn."),
    )
}
