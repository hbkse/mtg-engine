use crate::helpers::{cost, may_search_for_named};
use crate::ids::ASMORANOMARDICADAISTINACULDACAR;
use mtg_engine_core::ability::{Ability, Cost, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Asmoranomardicadaistinaculdacar: As long as you've discarded a card this turn, you may pay {B/R} to cast this spell.
// When Asmoranomardicadaistinaculdacar enters, you may search your library for a card named The Underworld Cookbook, reveal it, put it into your hand, then shuffle.
// Sacrifice two Foods: Target creature deals 6 damage to itself.
pub fn card() -> CardDefinition {
    let food = || Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Food").you_control());
    // Rule 202.1b: it has no mana cost, so it can't be cast for it (118.6).
    CardDefinition::creature(
        ASMORANOMARDICADAISTINACULDACAR,
        "Asmoranomardicadaistinaculdacar",
        "",
        &["Human", "Wizard"],
        3,
        3,
    )
    .legendary()
    .with_color_indicator(&[Color::Black, Color::Red])
    // Rule 118.9: an alternative cost, while the condition holds.
    .with_ability(Ability::AlternativeCost {
        cost: cost("{B/R}"),
        condition: Some(Condition::happened_this_turn(EventFilter::discarded(Who::You))),
        additional: vec![],
        spend_only_mana_from: None,
    })
    .with_ability(
        Ability::when_enters(may_search_for_named("The Underworld Cookbook"))
            .with_text("When Asmoranomardicadaistinaculdacar enters, you may search your library for a card named The Underworld Cookbook, reveal it, put it into your hand, then shuffle."),
    )
    .with_ability(
        Ability::activated(
            vec![food(), food()],
            vec![TargetSpec::creature()],
            // The target is the source of the damage (rule 120.7).
            Effect::DealDamage {
                from: Objects::Target(0),
                to: DamageTo::Target(0),
                amount: Amount::Fixed(6),
            },
        )
        .with_text("Sacrifice two Foods: Target creature deals 6 damage to itself."),
    )
}
