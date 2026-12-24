use crate::helpers::*;
use crate::ids::VIVIEN_MONSTERS_ADVOCATE;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::*;

// Vivien, Monsters' Advocate: You may look at the top card of your library any time.
// You may cast creature spells from the top of your library.
// +1: Create a 3/3 green Beast creature token. Put your choice of a reach counter, a vigilance counter, or a trample counter on it.
// −2: When you next cast a creature spell this turn, search your library for a creature card with lesser mana value, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(VIVIEN_MONSTERS_ADVOCATE, "Vivien, Monsters' Advocate", "{3}{G}{G}", "Vivien", 3)
        .legendary()
        .with_ability(Ability::Static(StaticAbility::MayLookAtTopOfLibrary))
        .with_ability(Ability::Static(StaticAbility::MayPlay {
            exiled_instead_of_graveyard: false,
            filter: ObjectFilter::card_in_library()
                .you_control()
                .with_type(CardType::Creature)
                .top_of_library(),
            cast_only: true,
            free: false,
            once_per_type: false,
            condition: None,
            additional_costs: vec![],
            life_for_mana_value: false,
        }))
        .with_ability(
            Ability::loyalty(
                1,
                vec![],
                Effect::seq(vec![
                    Effect::create_tokens(token("iko", token_ids::BEAST_3_3_GREEN), 1).named("created"),
                    Effect::ChoiceOf(vec![
                        put_counters(Objects::named("created"), named("reach"), 1),
                        put_counters(Objects::named("created"), named("vigilance"), 1),
                        put_counters(Objects::named("created"), named("trample"), 1),
                    ]),
                ]),
            )
            .with_text("+1: Create a 3/3 green Beast creature token. Put your choice of a reach counter, a vigilance counter, or a trample counter on it."),
        )
        .with_ability(
            Ability::loyalty(
                -2,
                vec![],
                Effect::delayed(
                    DelayedAt::YouNextCast(ObjectFilter::spell().with_type(CardType::Creature)),
                    Effect::search_library(
                        ObjectFilter::card_in_library()
                            .with_type(CardType::Creature)
                            .max_mana_value_amount(Amount::Plus(
                                Box::new(Amount::Quantity {
                                    of: Objects::Triggering,
                                    what: Quantity::ManaValue,
                                }),
                                -1,
                            )),
                        1,
                        CardDestination::Battlefield,
                    ),
                )
                .this_turn(),
            )
            .with_text("−2: When you next cast a creature spell this turn, search your library for a creature card with lesser mana value, put it onto the battlefield, then shuffle."),
        )
}
