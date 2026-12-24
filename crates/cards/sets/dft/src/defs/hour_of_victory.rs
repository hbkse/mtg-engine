use crate::helpers::*;
use crate::ids::HOUR_OF_VICTORY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Hour of Victory: Start your engines!
// When this enchantment enters, create a 2/2 black Zombie creature token.
// Max speed — {1}{B}, Sacrifice this enchantment: Search your library for a card, put it into your hand, then shuffle. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HOUR_OF_VICTORY, "Hour of Victory", "{2}{B}")
        .with_ability(Ability::start_your_engines())
        .with_ability(
            Ability::when_enters(Effect::create_tokens(
                token("dft", token_ids::ZOMBIE_2_2_BLACK),
                1,
            ))
            .with_text("When this enchantment enters, create a 2/2 black Zombie creature token."),
        )
        .with_ability(Ability::max_speed(
            Ability::activated_sorcery(
                vec![mana("{1}{B}"), Cost::SacrificeThis],
                vec![],
                Effect::Search {
                    shuffle: true,
                    filter: ObjectFilter::card_in_library(),
                    max: Amount::Fixed(1),
                    together: vec![],
                    destination: CardDestination::Hand,
                },
            )
            .with_text("Max speed — {1}{B}, Sacrifice this enchantment: Search your library for a card, put it into your hand, then shuffle. Activate only as a sorcery."),
        ))
}
