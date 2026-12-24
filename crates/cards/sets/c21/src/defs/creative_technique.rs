use crate::ids::CREATIVE_TECHNIQUE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, Objects, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Creative Technique: Demonstrate (When you cast this spell, you may copy it. If you do, choose an opponent to also copy it.)
// Shuffle your library, then reveal cards from the top of it until you reveal a nonland card. Exile that card and put the rest on the bottom of your library in a random order. You may cast the exiled card without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CREATIVE_TECHNIQUE, "Creative Technique", "{4}{R}")
        .with_ability(Ability::demonstrate())
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::Shuffle {
                    player: PlayerRef::Controller,
                },
                Effect::RevealUntil {
                    player: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_library().not_type(CardType::Land),
                    destination: CardDestination::Exile,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    count: None,
                    choose: None,
                }
                .named("exiled"),
                Effect::CastIfAble {
                    less: 0,
                    what: Objects::named("exiled"),
                    player: PlayerRef::Controller,
                    free: true,
                    optional: true,
                    exiled_instead_of_graveyard: false,
                    cost: None,
                    any_mana: false,
                    transformed: false,
                    face_down: false,
                    spell_max_mana_value: None,
                    spells: None,
                },
            ]),
        )
}
