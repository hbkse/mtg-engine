use crate::ids::TEMPEST_HAWK;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Tempest Hawk: Flying
// Whenever this creature deals combat damage to a player, you may search your library for a card named Tempest Hawk, reveal it, put it into your hand, then shuffle.
// A deck can have any number of cards named Tempest Hawk.
// (The last line is a deck-construction rule: nothing to write.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(TEMPEST_HAWK, "Tempest Hawk", "{2}{W}", &["Bird"], 2, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::Search {
                        shuffle: true,
                        filter: ObjectFilter::card_in_library().named("Tempest Hawk"),
                        max: Amount::Fixed(1),
                        together: vec![],
                        destination: CardDestination::Hand,
                    }),
                },
            )
            .with_text("Whenever this creature deals combat damage to a player, you may search your library for a card named Tempest Hawk, reveal it, put it into your hand, then shuffle."),
        )
}
