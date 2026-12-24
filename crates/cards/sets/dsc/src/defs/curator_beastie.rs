use crate::helpers::*;
use crate::ids::CURATOR_BEASTIE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::object::CounterKind;

// Curator Beastie: Reach
// Colorless creatures you control enter with two additional +1/+1 counters on them.
// Whenever this creature enters or attacks, manifest dread. (Look at the top two cards of your library. Put one onto the battlefield face down as a 2/2 creature and the other into your graveyard. Turn it face up any time for its mana cost if it's a creature card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CURATOR_BEASTIE,
        "Curator Beastie",
        "{4}{G}{G}",
        &["Beast"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: creatures_you_control().colorless(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(2),
        condition: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::manifest_dread(),
        )
        .with_text("Whenever this creature enters or attacks, manifest dread."),
    )
}
