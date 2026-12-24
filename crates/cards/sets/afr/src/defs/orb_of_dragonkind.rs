use crate::helpers::{mana, mana_ability};
use crate::ids::ORB_OF_DRAGONKIND;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, ManaProduce, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::ManaRestriction;
use mtg_engine_core::target::ObjectFilter;

// Orb of Dragonkind: {1}, {T}: Add two mana in any combination of colors. Spend this mana only to cast Dragon spells or activate abilities of Dragons.
// {R}, {T}, Sacrifice this artifact: Look at the top seven cards of your library. You may reveal a Dragon card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ORB_OF_DRAGONKIND, "Orb of Dragonkind", "{1}{R}")
        .with_ability(mana_ability(
            vec![mana("{1}"), Cost::Tap],
            Effect::ProduceMana {
                mana: ManaProduce::any_combination(Amount::Fixed(2)),
                restriction: Some(ManaRestriction {
                    spells: Some(ObjectFilter::spell().subtype("Dragon")),
                    // "Dragons" without a zone are permanents (109.2), not cards elsewhere.
                    abilities_of: Some(ObjectFilter::permanent().subtype("Dragon")),
                    ..Default::default()
                }),
                rider: None,
                persistent: false,
            },
        ))
        .with_ability(
            Ability::activated(
                vec![mana("{R}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibraryAmount(Amount::Fixed(7)),
                    filter: ObjectFilter::card_in_library().subtype("Dragon"),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    together: vec![],
                },
            )
            .with_text("{R}, {T}, Sacrifice this artifact: Look at the top seven cards of your library. You may reveal a Dragon card from among them and put it into your hand. Put the rest on the bottom of your library in a random order."),
        )
}
