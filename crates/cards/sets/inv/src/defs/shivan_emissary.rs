use crate::ids::SHIVAN_EMISSARY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shivan Emissary: Kicker {1}{B}
// When this creature enters, if it was kicked, destroy target nonblack creature. It can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHIVAN_EMISSARY, "Shivan Emissary", "{2}{R}", &["Human", "Wizard"], 1, 1)
        .with_ability(Ability::kicker("{1}{B}"))
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::Kicked,
                vec![TargetSpec::object(
                    ObjectFilter::creature().not_color(Color::Black),
                )],
                Effect::destroy_no_regeneration(Objects::Target(0)),
            )
            .with_text("When this creature enters, if it was kicked, destroy target nonblack creature. It can't be regenerated."),
        )
}
