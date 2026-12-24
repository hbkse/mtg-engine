use crate::helpers::*;
use crate::ids::MISFORTUNE_TELLER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Misfortune Teller: Deathtouch
// Whenever this creature enters or deals combat damage to a player, exile target card from a graveyard. If it was a creature card, create a 2/2 black Rogue creature token. If it was a land card, create a Treasure token. Otherwise, you gain 3 life.
pub fn card() -> CardDefinition {
    // Rule 608.2h: the card as it was exiled.
    let was = |t: CardType| Condition::Matches {
        what: Objects::named("exiled"),
        filter: ObjectFilter::in_zone(FilterZone::Any).with_type(t),
    };
    CardDefinition::creature(
        MISFORTUNE_TELLER,
        "Misfortune Teller",
        "{3}{B}",
        &["Human", "Warlock"],
        3,
        1,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_enters(),
                Trigger::this_deals_combat_damage_to_player(),
            ]),
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                // A land creature card is both.
                Effect::when(
                    was(CardType::Creature),
                    Effect::create_tokens(token("ncc", token_ids::ROGUE), 1),
                ),
                Effect::when(
                    was(CardType::Land),
                    Effect::create_tokens(token("ncc", token_ids::TREASURE), 1),
                ),
                Effect::when(
                    Condition::Not(Box::new(Condition::Any(vec![
                        was(CardType::Creature),
                        was(CardType::Land),
                    ]))),
                    Effect::gain_life(3),
                ),
            ]),
        )
        .with_text("Whenever this creature enters or deals combat damage to a player, exile target card from a graveyard. If it was a creature card, create a 2/2 black Rogue creature token. If it was a land card, create a Treasure token. Otherwise, you gain 3 life."),
    )
}
