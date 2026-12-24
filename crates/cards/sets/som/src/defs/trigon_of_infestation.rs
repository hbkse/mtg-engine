use crate::helpers::*;
use crate::ids::TRIGON_OF_INFESTATION;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Trigon of Infestation: This artifact enters with three charge counters on it.
// {G}{G}, {T}: Put a charge counter on this artifact.
// {2}, {T}, Remove a charge counter from this artifact: Create a 1/1 green Phyrexian Insect creature token with infect.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TRIGON_OF_INFESTATION, "Trigon of Infestation", "{4}")
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: named("charge"),
            count: Amount::Fixed(3),
            condition: None,
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{G}{G}"), Cost::Tap],
                vec![],
                put_counters(Objects::This, named("charge"), 1),
            )
            .with_text("{G}{G}, {T}: Put a charge counter on this artifact."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    mana("{2}"),
                    Cost::Tap,
                    Cost::RemoveCounters {
                        counter: named("charge"),
                        count: 1,
                    },
                ],
                vec![],
                Effect::create_tokens(token("som", token_ids::INSECT_1_1_GREEN_INFECT), 1),
            )
            .with_text("{2}, {T}, Remove a charge counter from this artifact: Create a 1/1 green Phyrexian Insect creature token with infect."),
        )
}
