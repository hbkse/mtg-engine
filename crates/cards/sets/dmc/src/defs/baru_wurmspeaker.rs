use crate::helpers::*;
use crate::ids::BARU_WURMSPEAKER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Baru, Wurmspeaker: Wurms you control get +2/+2 and have trample.
// {7}{G}, {T}: Create a 4/4 green Wurm creature token. This ability costs {X} less to activate, where X is the greatest power among Wurms you control.
pub fn card() -> CardDefinition {
    let wurms = || ObjectFilter::permanent().subtype("Wurm").you_control();
    CardDefinition::creature(BARU_WURMSPEAKER, "Baru, Wurmspeaker", "{2}{G}{G}", &["Human", "Druid"], 3, 3)
        .legendary()
        .with_ability(Ability::anthem(wurms(), 2, 2))
        .with_ability(Ability::grant(wurms(), Keyword::Trample))
        .with_ability(
            Ability::Activated(ActivatedAbility {
                // Rule 601.2f: only the generic part is reduced.
                costs_less: Some(Amount::Aggregate {
                    over: Objects::Matching(wurms()),
                    what: Aggregate::GreatestPower,
                }),
                ..ActivatedAbility::new(
                    vec![mana("{7}{G}"), Cost::Tap],
                    vec![],
                    Effect::create_tokens(token("dmu", token_ids::WURM_4_4_GREEN), 1),
                )
            })
            .with_text("{7}{G}, {T}: Create a 4/4 green Wurm creature token. This ability costs {X} less to activate, where X is the greatest power among Wurms you control."),
        )
}
