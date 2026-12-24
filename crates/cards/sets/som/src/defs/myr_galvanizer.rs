use crate::helpers::*;
use crate::ids::MYR_GALVANIZER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Myr Galvanizer: Other Myr creatures you control get +1/+1.
// {1}, {T}: Untap each other Myr you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MYR_GALVANIZER, "Myr Galvanizer", "{3}", &["Myr"], 2, 2)
        .also_type(CardType::Artifact)
        .with_ability(Ability::anthem(
            creatures_you_control().subtype("Myr").other(),
            1,
            1,
        ))
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap],
                vec![],
                // "Each other Myr you control": any Myr permanent.
                Effect::Untap(Objects::Matching(
                    ObjectFilter::permanent()
                        .subtype("Myr")
                        .you_control()
                        .other(),
                )),
            )
            .with_text("{1}, {T}: Untap each other Myr you control."),
        )
}
