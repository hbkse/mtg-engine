use crate::ids::RAMPANT_FROGANTUA;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Rampant Frogantua: Trample
// This creature gets +10/+10 for each player who has lost the game.
// Whenever this creature deals combat damage to a player, you may mill that many cards. Put any number of land cards from among them onto the battlefield tapped.
pub fn card() -> CardDefinition {
    // Rule 104.2a: with two players the game ends as the first one loses,
    // so whoever has lost lost this turn.
    let ten_for_each_loser = || {
        Amount::Scaled(
            Box::new(Amount::CountEvents {
                event: EventFilter::new(EventKind::PlayerLost),
                window: Window::ThisGame,
            }),
            10,
        )
    };
    CardDefinition::creature(
        RAMPANT_FROGANTUA,
        "Rampant Frogantua",
        "{2}{G}",
        &["Frog"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: ten_for_each_loser(),
        toughness: ten_for_each_loser(),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                // Rule 701.17b: not offered with fewer cards in the library.
                Effect::Optional {
                    effect: Box::new(Effect::Mill {
                        player: PlayerRef::Controller,
                        count: Amount::EventAmount,
                    }),
                }
                .named("milled"),
                // Rule 701.17c: wherever the milled cards went.
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Those(Objects::named("milled")),
                    filter: ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Land),
                    min: 0,
                    max: u32::MAX,
                    destination: CardDestination::BattlefieldTapped,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ]),
        )
        .with_text("Whenever this creature deals combat damage to a player, you may mill that many cards. Put any number of land cards from among them onto the battlefield tapped."),
    )
}
