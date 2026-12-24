use crate::helpers::*;
use crate::ids::UCHBENBAK_THE_GREAT_MISTAKE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::FilterZone;

// Uchbenbak, the Great Mistake: Vigilance, menace
// Descend 8 — {4}{U}{B}: Return this card from your graveyard to the battlefield with a finality counter on it. Activate only if there are eight or more permanent cards in your graveyard and only as a sorcery. (If a creature with a finality counter on it would die, exile it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UCHBENBAK_THE_GREAT_MISTAKE,
        "Uchbenbak, the Great Mistake",
        "{3}{U}{B}",
        &["Skeleton", "Horror"],
        6,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance, Keyword::Menace])
    .with_ability(
        activated(
            vec![mana("{4}{U}{B}")],
            vec![],
            Effect::PutOntoBattlefield {
                what: Objects::This,
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![(CounterKind::finality(), Amount::Fixed(1))],
            },
            true,
            true,
            Some(Condition::AmountAtLeast {
                amount: count(permanent_card(FilterZone::Graveyard).you_control()),
                n: 8,
            }),
        )
        .with_text("Descend 8 — {4}{U}{B}: Return this card from your graveyard to the battlefield with a finality counter on it. Activate only if there are eight or more permanent cards in your graveyard and only as a sorcery."),
    )
}
