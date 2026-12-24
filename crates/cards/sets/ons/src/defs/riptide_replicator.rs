use crate::helpers::*;
use crate::ids::RIPTIDE_REPLICATOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Riptide Replicator: As this artifact enters, choose a color and a creature type.
// This artifact enters with X charge counters on it.
// {4}, {T}: Create an X/X creature token of the chosen color and type, where X is the number of charge counters on this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(RIPTIDE_REPLICATOR, "Riptide Replicator", "{X}{4}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: named("charge"),
            count: Amount::X,
            condition: None,
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{4}"), Cost::Tap],
                vec![],
                Effect::sized_tokens_of_chosen_color_and_type(
                    Amount::Fixed(1),
                    Amount::Quantity { of: Objects::This, what: Quantity::Counters(named("charge")) },
                ),
            )
            .with_text("{4}, {T}: Create an X/X creature token of the chosen color and type, where X is the number of charge counters on this artifact."),
        )
}
