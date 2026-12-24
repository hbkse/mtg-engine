use crate::helpers::*;
use crate::ids::BEN_BEN_AKKI_HERMIT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Ben-Ben, Akki Hermit: {T}: Ben-Ben deals damage to target attacking creature equal to the number of untapped Mountains you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BEN_BEN_AKKI_HERMIT, "Ben-Ben, Akki Hermit", "{2}{R}{R}", &["Goblin", "Shaman"], 1, 1)
.legendary()
.with_ability(Ability::activated(vec![Cost::Tap], vec![TargetSpec::object(ObjectFilter::creature().attacking())], Effect::DealDamage { from: Objects::This, to: DamageTo::Target(0), amount: count(ObjectFilter::permanent().subtype("Mountain").you_control().tapped(false)) }).with_text("{T}: Ben-Ben deals damage to target attacking creature equal to the number of untapped Mountains you control."))
}
