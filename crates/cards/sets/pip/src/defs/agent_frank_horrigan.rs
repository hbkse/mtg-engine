use crate::ids::AGENT_FRANK_HORRIGAN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Agent Frank Horrigan: Trample
// Agent Frank Horrigan has indestructible as long as it attacked this turn.
// Whenever Agent Frank Horrigan enters or attacks, proliferate twice. (To proliferate, choose any number of permanents and/or players, then give each another counter of each kind already there.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AGENT_FRANK_HORRIGAN,
        "Agent Frank Horrigan",
        "{5}{B}{G}",
        &["Mutant", "Warrior"],
        8,
        6,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::as_long_as(
        // Rule 508.1: declared as an attacker, not put onto the battlefield attacking.
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::permanent().attacked_this_turn(),
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Indestructible)),
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::seq(vec![Effect::Proliferate, Effect::Proliferate]),
        )
        .with_text("Whenever Agent Frank Horrigan enters or attacks, proliferate twice."),
    )
}
