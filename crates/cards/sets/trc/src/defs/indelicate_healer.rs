use crate::helpers::*;
use crate::ids::INDELICATE_HEALER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Indelicate Healer: Whenever this creature or another Klingon or Warrior you control enters, creatures you control gain lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INDELICATE_HEALER,
        "Indelicate Healer",
        "{2}{W}",
        &["Klingon", "Warrior", "Doctor"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_enters(),
                // Rule 109.2: "Klingon or Warrior" without "creature" is any
                // permanent with either subtype.
                Trigger::enters(
                    ObjectFilter::permanent()
                        .subtype("Klingon")
                        .subtype("Warrior")
                        .you_control()
                        .other(),
                ),
            ]),
            vec![],
            Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Lifelink),
        )
        .with_text("Whenever this creature or another Klingon or Warrior you control enters, creatures you control gain lifelink until end of turn."),
    )
}
