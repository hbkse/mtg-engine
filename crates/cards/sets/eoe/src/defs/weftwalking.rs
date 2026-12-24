use crate::ids::WEFTWALKING;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// Weftwalking: When this enchantment enters, if you cast it, shuffle your hand and graveyard into your library, then draw seven cards.
// The first spell each player casts during each of their turns may be cast without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(WEFTWALKING, "Weftwalking", "{4}{U}{U}")
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::YouCastIt,
                vec![],
                Effect::seq(vec![
                    Effect::PutIntoLibrary {
                        what: Objects::Matching(ObjectFilter::in_zone(FilterZone::Any).any_of(
                            vec![
                                ObjectFilter::card_in_hand().you_control(),
                                ObjectFilter::card_in_graveyard().you_control(),
                            ],
                        )),
                        position: LibraryPosition::Shuffled,
                    },
                    Effect::draw(7),
                ]),
            )
            .with_text("When this enchantment enters, if you cast it, shuffle your hand and graveyard into your library, then draw seven cards."),
        )
        // Rules 118.9 / 601.3: it doesn't let a card be cast from anywhere
        // it couldn't be otherwise.
        .with_ability(Ability::Static(StaticAbility::cast_without_paying_mana_cost(ObjectFilter::spell()
                .controlled_by(ControllerFilter::ActivePlayer)
                .nth_spell_this_turn(1), Who::Any)))
}
