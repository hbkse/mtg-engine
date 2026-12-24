use crate::ids::MICHELANGELOS_TECHNIQUE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, Together};

// Michelangelo's Technique: Sneak {3}{G} (You may cast this spell for {3}{G} if you also return an unblocked attacker you control to hand during the declare blockers step.)
// Look at the top eight cards of your library. Put up to two creature cards with total mana value 6 or less from among them onto the battlefield and the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        MICHELANGELOS_TECHNIQUE,
        "Michelangelo's Technique",
        "{4}{G}",
    )
    .with_ability(Ability::sneak("{3}{G}"))
    .spell(
        vec![],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(8),
            filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
            min: 0,
            max: 2,
            destination: CardDestination::Battlefield,
            rest: RestDestination::BottomOfLibraryRandomOrder,
            together: vec![Together::TotalManaValueAtMost(Amount::Fixed(6))],
        },
    )
}
