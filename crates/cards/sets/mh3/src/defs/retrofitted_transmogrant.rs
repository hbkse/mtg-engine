use crate::helpers::*;
use crate::ids::RETROFITTED_TRANSMOGRANT;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;

// Retrofitted Transmogrant: {3}{B}: Return this card from your graveyard to the battlefield tapped with two +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RETROFITTED_TRANSMOGRANT, "Retrofitted Transmogrant", "{B}", &["Zombie"], 1, 1)
        .also_type(CardType::Artifact)
        .with_ability(graveyard_ability(
            vec![mana("{3}{B}")],
            Effect::PutOntoBattlefield {
                what: Objects::This,
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: true,
                counters: vec![(CounterKind::PlusOnePlusOne, Amount::Fixed(2))],
            },
            None,
            "{3}{B}: Return this card from your graveyard to the battlefield tapped with two +1/+1 counters on it.",
        ))
}
