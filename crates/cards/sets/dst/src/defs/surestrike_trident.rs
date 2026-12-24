use crate::helpers::*;
use crate::ids::SURESTRIKE_TRIDENT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::Quantity;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Surestrike Trident: Equipped creature has first strike and "{T}, Unattach Surestrike Trident: This creature deals damage equal to its power to target player or planeswalker."
// Equip {4} ({4}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SURESTRIKE_TRIDENT, "Surestrike Trident", "{2}")
.with_subtypes(&["Equipment"])
.with_ability(Ability::equip("{4}"))
.with_ability(Ability::grant(ObjectFilter::attached(), Keyword::FirstStrike))
.with_ability(have(ObjectFilter::attached(), Ability::activated(tap_and_unattach(), vec![TargetSpec::player_or_planeswalker()], deals_its(Objects::This, DamageTo::Target(0), Quantity::Power)).with_text("{T}, Unattach Surestrike Trident: This creature deals damage equal to its power to target player or planeswalker.")))
}
