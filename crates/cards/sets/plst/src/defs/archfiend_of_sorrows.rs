use crate::ids::ARCHFIEND_OF_SORROWS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Archfiend of Sorrows: Flying
// When this creature enters, creatures your opponents control get -2/-2 until end of turn.
// Unearth {3}{B}{B} ({3}{B}{B}: Return this card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ARCHFIEND_OF_SORROWS, "Archfiend of Sorrows", "{5}{B}{B}", &["Demon"], 4, 5)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::when_enters(Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature().opponent_controls()),
                power: Amount::Fixed(-2),
                toughness: Amount::Fixed(-2),
            })
            .with_text("When this creature enters, creatures your opponents control get -2/-2 until end of turn."),
        )
        .with_ability(Ability::unearth("{3}{B}{B}"))
}
