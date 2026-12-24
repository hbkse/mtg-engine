use crate::ids::OVERLORD_OF_THE_BALEMURK;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Overlord of the Balemurk: Impending 5—{1}{B} (If you cast this spell for its impending cost, it enters with five time counters and isn't a creature until the last is removed. At the beginning of your end step, remove a time counter from it.)
// Whenever this permanent enters or attacks, mill four cards, then you may return a non-Avatar creature card or a planeswalker card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OVERLORD_OF_THE_BALEMURK,
        "Overlord of the Balemurk",
        "{3}{B}{B}",
        &["Avatar", "Horror"],
        5,
        5,
    )
    .also_type(CardType::Enchantment)
    .impending(5, "{1}{B}")
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(4),
                },
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Graveyard,
                    filter: ObjectFilter::card_in_graveyard().any_of(vec![
                        ObjectFilter::in_zone(FilterZone::Any)
                            .with_type(CardType::Creature)
                            .not_subtype("Avatar"),
                        ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Planeswalker),
                    ]),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ]),
        )
        .with_text("Whenever this permanent enters or attacks, mill four cards, then you may return a non-Avatar creature card or a planeswalker card from your graveyard to your hand."),
    )
}
