use crate::helpers::*;
use crate::ids::BRASS_SQUIRE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Brass Squire: {T}: Attach target Equipment you control to target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BRASS_SQUIRE, "Brass Squire", "{3}", &["Myr"], 1, 3)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![
                    TargetSpec::object(
                        ObjectFilter::permanent().subtype("Equipment").you_control(),
                    ),
                    TargetSpec::object(creatures_you_control()).separate_word(),
                ],
                Effect::Attach {
                    what: Objects::Target(0),
                    to: Objects::Target(1),
                },
            )
            .with_text("{T}: Attach target Equipment you control to target creature you control."),
        )
}
