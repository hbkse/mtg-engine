use crate::helpers::*;
use crate::ids::SORATAMI_CLOUD_CHARIOT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::DamageShield;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Soratami Cloud Chariot: {2}: Target creature you control gains flying until end of turn.
// {2}: Prevent all combat damage that would be dealt to and dealt by target creature you control this turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SORATAMI_CLOUD_CHARIOT, "Soratami Cloud Chariot", "{5}")
.with_ability(Ability::activated(vec![mana("{2}")], vec![TargetSpec::object(creatures_you_control())], Effect::gain_keyword(Objects::Target(0), Flying)).with_text("{2}: Target creature you control gains flying until end of turn."))
.with_ability(Ability::activated(vec![mana("{2}")], vec![TargetSpec::object(creatures_you_control())], Effect::seq(vec![DamageShield::to(DamageTo::Target(0)).combat().effect(), DamageShield::dealt_by(Objects::Target(0)).combat().effect()])).with_text("{2}: Prevent all combat damage that would be dealt to and dealt by target creature you control this turn."))
}
