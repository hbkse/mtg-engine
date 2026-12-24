use crate::ids::MENELDOR_SWIFT_SAVIOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Meneldor, Swift Savior: Flying
// Whenever Meneldor deals combat damage to a player, exile up to one target creature you own, then return it to the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MENELDOR_SWIFT_SAVIOR,
        "Meneldor, Swift Savior",
        "{3}{U}",
        &["Bird", "Soldier"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![TargetSpec::object(ObjectFilter::creature().you_own()).optional()],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                Effect::PutOntoBattlefield {
                    what: Objects::named("exiled"),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
            ]),
        )
        .with_text("Whenever Meneldor deals combat damage to a player, exile up to one target creature you own, then return it to the battlefield under your control."),
    )
}
