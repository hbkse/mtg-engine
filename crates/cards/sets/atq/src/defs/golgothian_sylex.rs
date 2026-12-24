use crate::helpers::*;
use crate::ids::GOLGOTHIAN_SYLEX;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Golgothian Sylex: {1}, {T}: Each nontoken permanent with a name originally printed in the Antiquities expansion is sacrificed by its controller.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GOLGOTHIAN_SYLEX, "Golgothian Sylex", "{4}").with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![],
            Effect::its_controller_sacrifices(Objects::Matching(expansions::originally_printed_in(
                ObjectFilter::permanent().token(false),
                expansions::ANTIQUITIES,
            ))),
        )
        .with_text("{1}, {T}: Each nontoken permanent with a name originally printed in the Antiquities expansion is sacrificed by its controller."),
    )
}
