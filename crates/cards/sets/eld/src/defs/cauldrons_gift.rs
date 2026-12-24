use crate::helpers::*;
use crate::ids::CAULDRONS_GIFT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::object::CounterKind;

// Cauldron's Gift: Adamant — If at least three black mana was spent to cast this spell, mill four cards.
// You may choose a creature card in your graveyard. If you do, return it to the battlefield with an additional +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CAULDRONS_GIFT, "Cauldron's Gift", "{4}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::when(
                adamant(ManaType::Black),
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(4),
                },
            ),
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: creature_card_in_your_graveyard(),
                count: Amount::Fixed(1),
                add_to_chosen: false,
                per_type: false,
                up_to: true,
                together: vec![],
            }
            .named("chosen"),
            Effect::PutOntoBattlefield {
                what: Objects::named("chosen"),
                owner_controls: false,
                tapped: false,
                counters: vec![(CounterKind::PlusOnePlusOne, Amount::Fixed(1))],
                under: None,
                attached_to: None,
            },
        ]),
    )
}
