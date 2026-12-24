use crate::helpers::*;
use crate::ids::FELINE_SOVEREIGN;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Feline Sovereign: Other Cats you control get +1/+1 and have protection from Dogs.
// Whenever one or more Cats you control deal combat damage to a player, destroy up to one target artifact or enchantment that player controls.
pub fn card() -> CardDefinition {
    let other_cats = || {
        ObjectFilter::permanent()
            .you_control()
            .subtype("Cat")
            .other()
    };
    CardDefinition::creature(
        FELINE_SOVEREIGN,
        "Feline Sovereign",
        "{2}{G}",
        &["Cat"],
        2,
        3,
    )
    .with_ability(Ability::anthem(other_cats(), 1, 1))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: other_cats(),
        ability: Box::new(Ability::ProtectionFrom(
            ObjectFilter::in_zone(FilterZone::Any).subtype("Dog"),
        )),
    }))
    .with_ability(
        // Rule 603.2c: once for the Cats' damage dealt together.
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::player_dealt_damage(Who::Any, Some(true))
                    .source(ObjectFilter::permanent().you_control().subtype("Cat")),
            ),
            vec![TargetSpec::object(artifact_or_enchantment().triggering_player_controls()).optional()],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("Whenever one or more Cats you control deal combat damage to a player, destroy up to one target artifact or enchantment that player controls."),
    )
}
