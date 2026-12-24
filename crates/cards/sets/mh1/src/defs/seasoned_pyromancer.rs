use crate::helpers::*;
use crate::ids::SEASONED_PYROMANCER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Seasoned Pyromancer: When this creature enters, discard two cards, then draw two cards. For each nonland card discarded this way, create a 1/1 red Elemental creature token.
// {3}{R}{R}, Exile this card from your graveyard: Create two 1/1 red Elemental creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEASONED_PYROMANCER,
        "Seasoned Pyromancer",
        "{1}{R}{R}",
        &["Human", "Shaman"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            discard(2).named("discarded"),
            Effect::draw(2),
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("mh1", token_ids::ELEMENTAL_1_1_RED),
                count(
                    ObjectFilter::in_zone(FilterZone::Any)
                        .not_type(CardType::Land)
                        .among(Objects::named("discarded")),
                ),
            ),
        ]))
        .with_text("When this creature enters, discard two cards, then draw two cards. For each nonland card discarded this way, create a 1/1 red Elemental creature token."),
    )
    .with_ability(
        activated(
            vec![mana("{3}{R}{R}"), Cost::ExileThis],
            vec![],
            Effect::create_tokens(token("mh1", token_ids::ELEMENTAL_1_1_RED), 2),
            false,
            true,
            None,
        )
        .with_text("{3}{R}{R}, Exile this card from your graveyard: Create two 1/1 red Elemental creature tokens."),
    )
}
