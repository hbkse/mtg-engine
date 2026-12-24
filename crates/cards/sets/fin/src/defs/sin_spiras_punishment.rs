use crate::helpers::*;
use crate::ids::SIN_SPIRAS_PUNISHMENT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Sin, Spira's Punishment: Flying
// Whenever Sin enters or attacks, exile a permanent card from your graveyard at random, then create a tapped token that's a copy of that card. If the exiled card is a land card, repeat this process.
pub fn card() -> CardDefinition {
    let in_graveyard = || permanent_card(FilterZone::Graveyard).you_own();
    CardDefinition::creature(
        SIN_SPIRAS_PUNISHMENT,
        "Sin, Spira's Punishment",
        "{4}{B}{G}{U}",
        &["Leviathan", "Avatar"],
        7,
        7,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::RepeatWhile {
                effect: Box::new(Effect::seq(vec![
                    Effect::ChooseAtRandom {
                        among: Objects::Matching(in_graveyard()),
                        filter: in_graveyard(),
                        count: 1,
                    }.named("chosen"),
                    Effect::exile(Objects::named("chosen")).named("exiled"),
                    // Rule 608.2c: "the exiled card", after the token was
                    // created.
                    Effect::CreateTokenCopies {
                        attached_to: None,
                        of: Objects::named("exiled"),
                        count: Amount::Fixed(1),
                        extra: vec![],
                        extra_subtypes: vec![],
                        player: None,
                        except: Default::default(),
                        tapped: true,
},
                ])),
                condition: Condition::Matches {
                    what: Objects::named("exiled"),
                    filter: ObjectFilter::in_zone(FilterZone::Exile).with_type(CardType::Land),
                },
            },
        )
        .with_text("Whenever Sin enters or attacks, exile a permanent card from your graveyard at random, then create a tapped token that's a copy of that card. If the exiled card is a land card, repeat this process."),
    )
}
