use crate::ids::MIDVAST_PROTECTOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Midvast Protector: When this creature enters, target creature you control gains protection from the color of your choice until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MIDVAST_PROTECTOR, "Midvast Protector", "{3}{W}", &["Human", "Wizard"], 2, 3)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().you_control()],
                Effect::seq(vec![
                    Effect::ChooseColor,
                    Effect::gain_ability(
                        Objects::Target(0),
                        Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).chosen_color()),
                    ),
                ]),
            )
            .with_text("When this creature enters, target creature you control gains protection from the color of your choice until end of turn."),
        )
}
