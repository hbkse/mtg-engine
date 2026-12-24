use crate::helpers::*;
use crate::ids::MYTHOS_OF_BROKKOS;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Mythos of Brokkos: If {U}{B} was spent to cast this spell, search your library for a card, put that card into your graveyard, then shuffle.
// Return up to two permanent cards from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MYTHOS_OF_BROKKOS, "Mythos of Brokkos", "{2}{G}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::when(
                spent_both(ManaType::Blue, ManaType::Black),
                Effect::search_library(
                    ObjectFilter::card_in_library(),
                    1,
                    CardDestination::Graveyard,
                ),
            ),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Graveyard,
                filter: ObjectFilter::card_in_graveyard().you_own().any_type(&[
                    CardType::Artifact,
                    CardType::Battle,
                    CardType::Creature,
                    CardType::Enchantment,
                    CardType::Land,
                    CardType::Planeswalker,
                ]),
                min: 0,
                max: 2,
                destination: CardDestination::Hand,
                rest: RestDestination::Stay,
                together: vec![],
            },
        ]),
    )
}
