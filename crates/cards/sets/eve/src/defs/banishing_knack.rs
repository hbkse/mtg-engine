use crate::helpers::*;
use crate::ids::BANISHING_KNACK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Banishing Knack: Until end of turn, target creature gains "{T}: Return target nonland permanent to its owner's hand."
pub fn card() -> CardDefinition {
    CardDefinition::instant(BANISHING_KNACK, "Banishing Knack", "{U}").spell(
        vec![TargetSpec::creature()],
        Effect::gain_ability(
            Objects::Target(0),
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(nonland_permanent())],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("{T}: Return target nonland permanent to its owner's hand."),
        ),
    )
}
