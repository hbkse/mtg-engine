use crate::ids::APOSTLES_BLESSING;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Apostle's Blessing: ({W/P} can be paid with either {W} or 2 life.)
// Target artifact or creature you control gains protection from artifacts or from the color of your choice until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(APOSTLES_BLESSING, "Apostle's Blessing", "{1}{W/P}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .with_type(CardType::Creature)
                .you_control(),
        )],
        // The choice is made on resolution (rule 608.2d).
        Effect::ChoiceOf(vec![
            Effect::gain_ability(
                Objects::Target(0),
                Ability::ProtectionFrom(
                    ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact),
                ),
            )
            .worded("Protection from artifacts"),
            Effect::seq(vec![
                Effect::ChooseColor,
                Effect::gain_ability(
                    Objects::Target(0),
                    Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).chosen_color()),
                ),
            ])
            .worded("Protection from the color of your choice"),
        ]),
    )
}
