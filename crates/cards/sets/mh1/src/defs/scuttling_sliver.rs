use crate::helpers::*;
use crate::ids::SCUTTLING_SLIVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Scuttling Sliver: Sliver creatures you control have "{2}: Untap this creature."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCUTTLING_SLIVER,
        "Scuttling Sliver",
        "{2}{U}",
        &["Sliver", "Trilobite"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control().subtype("Sliver"),
        ability: Box::new(
            Ability::activated(vec![mana("{2}")], vec![], Effect::Untap(Objects::This))
                .with_text("{2}: Untap this creature."),
        ),
    }))
}
