use crate::ids::OATH_OF_NISSA;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Oath of Nissa: When Oath of Nissa enters, look at the top three cards of your library. You may reveal a creature, land, or planeswalker card from among them and put it into your hand. Put the rest on the bottom of your library in any order.
// You may spend mana as though it were mana of any color to cast planeswalker spells.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(OATH_OF_NISSA, "Oath of Nissa", "{G}")
        .legendary()
        .with_ability(
            Ability::when_enters(Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(3),
                filter: ObjectFilter::card_in_library().any_type(&[
                    CardType::Creature,
                    CardType::Land,
                    CardType::Planeswalker,
                ]),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryAnyOrder,
                together: vec![],
            })
            .with_text("When Oath of Nissa enters, look at the top three cards of your library. You may reveal a creature, land, or planeswalker card from among them and put it into your hand. Put the rest on the bottom of your library in any order."),
        )
        .with_ability(Ability::Static(StaticAbility::SpendManaAsThough {
            mana: None,
            as_color: None,
            spells: Some(ObjectFilter::spell().with_type(CardType::Planeswalker)),
            snow_only: false,
        }))
}
