use crate::ids::KHAN_DESPOT_BY_DESIGN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Khan, Despot by Design: Trample
// When Khan enters, he deals 1 damage to each opponent and each creature your opponents control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KHAN_DESPOT_BY_DESIGN,
        "Khan, Despot by Design",
        "{4}{R}",
        &["Human", "Rogue"],
        5,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::when_enters(Effect::damage_at_once(
            Objects::This,
            vec![
                (DamageTo::Players(PlayerRef::EachOpponent), Amount::Fixed(1)),
                (
                    DamageTo::Each(ObjectFilter::creature().opponent_controls()),
                    Amount::Fixed(1),
                ),
            ],
        ))
        .with_text("When Khan enters, he deals 1 damage to each opponent and each creature your opponents control."),
    )
}
