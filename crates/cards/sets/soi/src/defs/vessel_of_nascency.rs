use crate::helpers::*;
use crate::ids::VESSEL_OF_NASCENCY;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Vessel of Nascency: {1}{G}, Sacrifice this enchantment: Reveal the top four cards of your library. You may put an artifact, creature, enchantment, land, or planeswalker card from among them into your hand. Put the rest into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(VESSEL_OF_NASCENCY, "Vessel of Nascency", "{G}").with_ability(
        mtg_engine_core::ability::Ability::activated(
            vec![mana("{1}{G}"), Cost::SacrificeThis],
            vec![],
            Effect::seq(vec![
                Effect::Reveal(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(4)),
                }),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(4),
                    filter: ObjectFilter::card_in_library().any_type(&[
                        CardType::Artifact,
                        CardType::Creature,
                        CardType::Enchantment,
                        CardType::Land,
                        CardType::Planeswalker,
                    ]),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Graveyard,
                    together: vec![],
                },
            ]),
        )
        .with_text("{1}{G}, Sacrifice this enchantment: Reveal the top four cards of your library. You may put an artifact, creature, enchantment, land, or planeswalker card from among them into your hand. Put the rest into your graveyard."),
    )
}
