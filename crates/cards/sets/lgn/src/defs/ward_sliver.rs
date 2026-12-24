use crate::helpers::*;
use crate::ids::WARD_SLIVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Ward Sliver: As this creature enters, choose a color.
// All Slivers have protection from the chosen color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WARD_SLIVER, "Ward Sliver", "{4}{W}", &["Sliver"], 2, 2)
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
        .with_ability(have(
            of_type("Sliver"),
            Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).chosen_color()),
        ))
}
