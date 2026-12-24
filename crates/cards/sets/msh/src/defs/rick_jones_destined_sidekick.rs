use crate::helpers::*;
use crate::ids::RICK_JONES_DESTINED_SIDEKICK;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Rick Jones, Destined Sidekick: {3}, {T}: Mill four cards. You may put a Hero or enchantment card from among those cards into your hand. (To mill four cards, put the top four cards of your library into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RICK_JONES_DESTINED_SIDEKICK,
        "Rick Jones, Destined Sidekick",
        "{G}",
        &["Human", "Advisor"],
        0,
        3,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{3}"), Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(4),
                }.named("milled"),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Those(Objects::named("milled")),
                    filter: ObjectFilter::in_zone(FilterZone::Any)
                        .any_of(vec![
                            ObjectFilter::in_zone(FilterZone::Any).subtype("Hero"),
                            ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Enchantment),
                        ]),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ]),
        )
        .with_text("{3}, {T}: Mill four cards. You may put a Hero or enchantment card from among those cards into your hand."),
    )
}
