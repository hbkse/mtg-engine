use crate::helpers::*;
use crate::ids::KABIRA_EVANGEL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Kabira Evangel: Whenever this creature or another Ally you control enters, you may choose a color. If you do, Allies you control gain protection from the chosen color until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KABIRA_EVANGEL,
        "Kabira Evangel",
        "{2}{W}",
        &["Human", "Cleric", "Ally"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), another_ally_enters()]),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::ChooseColor,
                    Effect::gain_ability(
                        Objects::Matching(ObjectFilter::permanent().you_control().subtype("Ally")),
                        Ability::ProtectionFrom(
                            ObjectFilter::in_zone(FilterZone::Any).chosen_color(),
                        ),
                    ),
                ])),
            },
        )
        .with_text("Whenever this creature or another Ally you control enters, you may choose a color. If you do, Allies you control gain protection from the chosen color until end of turn."),
    )
}
