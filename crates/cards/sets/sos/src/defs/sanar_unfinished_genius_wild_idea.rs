use crate::helpers::*;
use crate::ids::SANAR_UNFINISHED_GENIUS_WILD_IDEA;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Who};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, CardDestination, Condition, Effect};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Sanar, Unfinished Genius: Sanar enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so unprepares it.)
// {T}: Create a Treasure token. Activate only if you've cast an instant or sorcery spell this turn.
// // Wild Idea: Search your library for an instant or sorcery card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SANAR_UNFINISHED_GENIUS_WILD_IDEA, "Sanar, Unfinished Genius", "{U}{R}", &["Goblin", "Sorcerer"], 0, 4)
        .legendary()
        .with_ability(Ability::enters_prepared())
        .with_ability(
            Ability::Activated(ActivatedAbility {
                condition: Some(Condition::happened_this_turn(EventFilter::cast(
                    Who::You,
                    instant_or_sorcery_spell(),
                ))),
                ..ActivatedAbility::new(
                    vec![Cost::Tap],
                    vec![],
                    Effect::create_tokens(token("sos", token_ids::TREASURE), 1),
                )
            })
            .with_text("{T}: Create a Treasure token. Activate only if you've cast an instant or sorcery spell this turn."),
        )
        .with_prepare_spell(
            CardDefinition::sorcery(SANAR_UNFINISHED_GENIUS_WILD_IDEA, "Wild Idea", "{3}{U}{R}").spell(
                vec![],
                Effect::Search {
                    shuffle: true,
                    filter: ObjectFilter::card_in_library().any_type(&[Instant, Sorcery]),
                    max: Amount::Fixed(1),
                    together: vec![],
                    destination: CardDestination::Hand,
                },
            ),
        )
}
