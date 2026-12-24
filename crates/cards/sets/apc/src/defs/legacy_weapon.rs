use crate::helpers::*;
use crate::ids::LEGACY_WEAPON;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Legacy Weapon: {W}{U}{B}{R}{G}: Exile target permanent.
// If Legacy Weapon would be put into a graveyard from anywhere, reveal Legacy Weapon and shuffle it into its owner's library instead.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(LEGACY_WEAPON, "Legacy Weapon", "{7}")
        .legendary()
        .with_ability(
            Ability::activated(
                vec![mana("{W}{U}{B}{R}{G}")],
                vec![TargetSpec::object(ObjectFilter::permanent())],
                Effect::exile(Objects::Target(0)),
            )
            .with_text("{W}{U}{B}{R}{G}: Exile target permanent."),
        )
        // Rule 614.1a.
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::PutIntoGraveyard {
                what: ObjectFilter::in_zone(FilterZone::Any).this(),
            },
            instead: Instead::ShuffleIntoLibrary,
        }))
}
