use crate::helpers::*;
use crate::ids::STORM_OF_MEMORIES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// Storm of Memories: Storm (When you cast this spell, copy it for each spell cast before it this turn.)
// Exile an instant or sorcery card with mana value 3 or less from your graveyard at random. You may cast it without paying its mana cost. If that spell would be put into a graveyard, exile it instead.
pub fn card() -> CardDefinition {
    let cards = || instant_or_sorcery_in_your_graveyard().max_mana_value(3);
    CardDefinition::sorcery(STORM_OF_MEMORIES, "Storm of Memories", "{2}{R}{R}{R}")
        .with_ability(Ability::storm())
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::ChooseAtRandom {
                    among: Objects::Matching(cards()),
                    filter: cards(),
                    count: 1,
                }
                .named("chosen"),
                Effect::exile(Objects::named("chosen")).named("exiled"),
                Effect::CastIfAble {
                    less: 0,
                    any_mana: false,
                    transformed: false,
                    face_down: false,
                    spell_max_mana_value: None,
                    spells: None,
                    what: Objects::named("exiled"),
                    player: PlayerRef::Controller,
                    free: true,
                    optional: true,
                    exiled_instead_of_graveyard: true,
                    cost: None,
                },
            ]),
        )
}
