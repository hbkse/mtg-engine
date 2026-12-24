use crate::helpers::*;
use crate::ids::GALLIA_TRAGIC_HOST;
use mtg_engine_core::ability::{Cost, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Gallia, Tragic Host: Menace (This creature can't be blocked except by two or more creatures.) {4}{B}, Exile another creature card from your graveyard: Return this card from your graveyard to the battlefield tapped with a +1/+1 counter on her.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GALLIA_TRAGIC_HOST,
        "Gallia, Tragic Host",
        "{1}{B}",
        &["Zombie", "Satyr"],
        2,
        1,
    )
    .legendary()
    .with_keywords(&[Menace])
    .with_ability(
        from_graveyard(
            vec![
                mana("{4}{B}"),
                Cost::ExileMatching(
                    ObjectFilter::card_in_graveyard()
                        .with_type(CardType::Creature)
                        .you_control()
                        .other(),
                ),
            ],
            vec![],
            Effect::PutOntoBattlefield {
                what: Objects::This,
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: true,
                counters: vec![(CounterKind::PlusOnePlusOne, Amount::Fixed(1))],
            },
            false,
        )
        .with_text("{4}{B}, Exile another creature card from your graveyard: Return this card from your graveyard to the battlefield tapped with a +1/+1 counter on her."),
    )
}
