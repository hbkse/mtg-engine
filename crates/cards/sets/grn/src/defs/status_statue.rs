use crate::helpers::*;
use crate::ids::STATUS_STATUE;
use mtg_engine_core::ability::Keyword::Deathtouch;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Status // Statue
// Status ({B/G}, Instant): Target creature gets +1/+1 and gains deathtouch until end of turn.
// Statue ({2}{B}{G}, Instant): Destroy target artifact, creature, or enchantment.
pub fn card() -> CardDefinition {
    let id = STATUS_STATUE;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Status", "{B/G}").spell(
            vec![TargetSpec::creature()],
            pump_and_grant(0, 1, 1, Deathtouch),
        ),
        CardDefinition::instant(id, "Statue", "{2}{B}{G}").spell(
            vec![TargetSpec::object(ObjectFilter::permanent().any_type(&[
                CardType::Artifact,
                CardType::Creature,
                CardType::Enchantment,
            ]))],
            Effect::Destroy(Objects::Target(0)),
        ),
    )
}
