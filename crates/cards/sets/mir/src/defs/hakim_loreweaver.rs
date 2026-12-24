use crate::helpers::*;
use crate::ids::HAKIM_LOREWEAVER;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Hakim, Loreweaver: Flying
// {U}{U}: Return target Aura card from your graveyard to the battlefield attached to Hakim. Activate only during your upkeep and only if Hakim isn't enchanted.
// {U}{U}, {T}: Destroy all Auras attached to Hakim.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAKIM_LOREWEAVER,
        "Hakim, Loreweaver",
        "{3}{U}{U}",
        &["Human", "Wizard"],
        2,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::All(vec![
                Condition::YourTurn,
                Condition::DuringStep(Step::Upkeep),
                Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::permanent().enchanted(false),
                },
            ])),
            ..ActivatedAbility::new(
                vec![mana("{U}{U}")],
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard().you_own().subtype("Aura"),
                )],
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    tapped: false,
                    counters: vec![],
                    under: None,
                    attached_to: Some(Objects::This),
                },
            )
        })
        .with_text("{U}{U}: Return target Aura card from your graveyard to the battlefield attached to Hakim. Activate only during your upkeep and only if Hakim isn't enchanted."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}{U}"), Cost::Tap],
            vec![],
            Effect::Destroy(Objects::Matching(
                ObjectFilter::permanent().subtype("Aura").attached_to_this(),
            )),
        )
        .with_text("{U}{U}, {T}: Destroy all Auras attached to Hakim."),
    )
}
