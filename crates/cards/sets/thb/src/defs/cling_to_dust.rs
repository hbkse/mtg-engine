use crate::ids::CLING_TO_DUST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Cling to Dust: Exile target card from a graveyard. If it was a creature card, you gain 3 life. Otherwise, you draw a card.
// Escape—{3}{B}, Exile five other cards from your graveyard. (You may cast this card from your graveyard for its escape cost.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(CLING_TO_DUST, "Cling to Dust", "{B}")
        .spell(
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                // Rule 608.2h: the card as it was exiled.
                Effect::if_else(
                    Condition::Matches {
                        what: Objects::named("exiled"),
                        filter: ObjectFilter::in_zone(FilterZone::Any)
                            .with_type(CardType::Creature),
                    },
                    Effect::gain_life(3),
                    Effect::draw(1),
                ),
            ]),
        )
        .with_ability(Ability::escape("{3}{B}", 5))
}
