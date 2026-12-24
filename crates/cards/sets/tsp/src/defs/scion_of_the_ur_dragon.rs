use crate::helpers::*;
use crate::ids::SCION_OF_THE_UR_DRAGON;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Scion of the Ur-Dragon: Flying
// {2}: Search your library for a Dragon permanent card and put it into your graveyard. If you do, Scion of the Ur-Dragon becomes a copy of that card until end of turn. Then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCION_OF_THE_UR_DRAGON,
        "Scion of the Ur-Dragon",
        "{W}{U}{B}{R}{G}",
        &["Dragon", "Avatar"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{2}")],
            vec![],
            Effect::seq(vec![
                Effect::search_library(
                    ObjectFilter::card_in_library()
                        .subtype("Dragon")
                        .with_type(CardType::Artifact)
                        .with_type(CardType::Creature)
                        .with_type(CardType::Enchantment)
                        .with_type(CardType::Land)
                        .with_type(CardType::Planeswalker)
                        .with_type(CardType::Battle),
                    1,
                    CardDestination::Graveyard,
                ).named("found"),
                // "If you do": a card was put into the graveyard.
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: count(ObjectFilter::card_in_graveyard().among(Objects::named("found"))),
                        n: 1,
                    },
                    Effect::BecomeCopy {
                        what: Objects::This,
                        of: Objects::named("found"),
                        except: CopyExceptions::default(),
                        keep_this_ability: false,
                        until_end_of_turn: true,
                    },
                ),
            ]),
        )
        .with_text("{2}: Search your library for a Dragon permanent card and put it into your graveyard. If you do, Scion of the Ur-Dragon becomes a copy of that card until end of turn. Then shuffle."),
    )
}
