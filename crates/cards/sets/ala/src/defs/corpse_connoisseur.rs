use crate::ids::CORPSE_CONNOISSEUR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Corpse Connoisseur: When this creature enters, you may search your library for a creature card, put that card into your graveyard, then shuffle.
// Unearth {3}{B} ({3}{B}: Return this card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CORPSE_CONNOISSEUR,
        "Corpse Connoisseur",
        "{4}{B}",
        &["Zombie", "Wizard"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::Search {
                    shuffle: true,
                    filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                    max: Amount::Fixed(1),
                    together: vec![],
                    destination: CardDestination::Graveyard,
                }),
            },
        )
        .with_text("When this creature enters, you may search your library for a creature card, put that card into your graveyard, then shuffle."),
    )
    .with_ability(Ability::unearth("{3}{B}"))
}
