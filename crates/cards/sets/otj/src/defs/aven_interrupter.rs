use crate::ids::AVEN_INTERRUPTER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Aven Interrupter: Flash
// Flying
// When this creature enters, exile target spell. It becomes plotted. (Its owner may cast it as a sorcery on a later turn without paying its mana cost.)
// Spells your opponents cast from graveyards or from exile cost {2} more to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVEN_INTERRUPTER,
        "Aven Interrupter",
        "{1}{W}{W}",
        &["Bird", "Rogue"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
    .with_ability(
        // Rule 702.170c: exiled (not countered), the card becomes plotted.
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::spell()],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                Effect::BecomePlotted(Objects::named("exiled")),
            ]),
        )
        .with_text("When this creature enters, exile target spell. It becomes plotted."),
    )
    .with_ability(Ability::Static(StaticAbility::CostIncrease {
        spells: ObjectFilter::spell().opponent_controls().any_of(vec![
            ObjectFilter::spell().cast_from(FilterZone::Graveyard),
            ObjectFilter::spell().cast_from(FilterZone::Exile),
        ]),
        amount: 2,
    }))
}
