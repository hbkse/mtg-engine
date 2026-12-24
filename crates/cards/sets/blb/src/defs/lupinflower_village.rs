use crate::helpers::*;
use crate::ids::LUPINFLOWER_VILLAGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, ManaProduce, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::{ManaRestriction, ManaType::*};
use mtg_engine_core::target::ObjectFilter;

// Lupinflower Village: {T}: Add {C}.
// {T}: Add {W}. Spend this mana only to cast a creature spell.
// {1}{W}, {T}, Sacrifice this land: Look at the top six cards of your library. You may reveal a Bat, Bird, Mouse, or Rabbit card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::land(LUPINFLOWER_VILLAGE, "Lupinflower Village")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::Fixed(vec![White]),
            restriction: Some(ManaRestriction {
                spells: Some(ObjectFilter::spell().with_type(CardType::Creature)),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{1}{W}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(6),
                    filter: ObjectFilter::card_in_library()
                        .subtype("Bat")
                        .subtype("Bird")
                        .subtype("Mouse")
                        .subtype("Rabbit"),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    together: vec![],
                },
            )
            .with_text("{1}{W}, {T}, Sacrifice this land: Look at the top six cards of your library. You may reveal a Bat, Bird, Mouse, or Rabbit card from among them and put it into your hand. Put the rest on the bottom of your library in a random order."),
        )
}
