use crate::helpers::*;
use crate::ids::ASPIRING_CHAMPION;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, Condition, DamageTo, Effect, Objects, PlayerRef, Quantity,
    RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Aspiring Champion: Menace
// Ruinous Ascension — When this creature deals combat damage to a player, sacrifice it. If you do, reveal cards from the top of your library until you reveal a creature card. Put that card onto the battlefield, then shuffle the rest into your library. If that creature is a Demon, it deals damage equal to its power to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ASPIRING_CHAMPION,
        "Aspiring Champion",
        "{3}{R}",
        &["Astartes", "Warrior"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                // Rule 701.21a: mandatory, and only if you still control it.
                Effect::sacrifice(Objects::Matching(ObjectFilter::attached_self()))
                    .named("sacrificed"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("sacrificed"),
                        n: 1,
                    },
                    Effect::seq(vec![
                        Effect::RevealUntil {
                            player: PlayerRef::Controller,
                            filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                            destination: CardDestination::Battlefield,
                            rest: RestDestination::ShuffleLibrary,
                            count: None,
                            choose: None,
                        }
                        .named("creature"),
                        Effect::when(
                            Condition::Matches {
                                what: Objects::named("creature"),
                                filter: ObjectFilter::permanent().subtype("Demon"),
                            },
                            deals_its(
                                Objects::named("creature"),
                                DamageTo::Players(PlayerRef::EachOpponent),
                                Quantity::Power,
                            ),
                        ),
                    ]),
                ),
            ]),
        )
        .with_text("Ruinous Ascension — When this creature deals combat damage to a player, sacrifice it. If you do, reveal cards from the top of your library until you reveal a creature card. Put that card onto the battlefield, then shuffle the rest into your library. If that creature is a Demon, it deals damage equal to its power to each opponent."),
    )
}
