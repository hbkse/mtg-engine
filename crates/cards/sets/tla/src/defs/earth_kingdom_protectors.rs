use crate::ids::EARTH_KINGDOM_PROTECTORS;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Earth Kingdom Protectors: Vigilance
// Sacrifice this creature: Another target Ally you control gains indestructible until end of turn. (Damage and effects that say "destroy" don't destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EARTH_KINGDOM_PROTECTORS,
        "Earth Kingdom Protectors",
        "{W}",
        &["Human", "Soldier", "Ally"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![
                TargetSpec::object(ObjectFilter::permanent().subtype("Ally"))
                    .you_control()
                    .other(),
            ],
            Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
        )
        .with_text("Sacrifice this creature: Another target Ally you control gains indestructible until end of turn. (Damage and effects that say \"destroy\" don't destroy it.)"),
    )
}
