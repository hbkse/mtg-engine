use crate::helpers::*;
use crate::ids::URZA_ASSEMBLES_THE_TITANS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Urza Assembles the Titans: Read ahead (Choose a chapter and start with that many lore counters. Add one after your draw step. Skipped chapters don't trigger. Sacrifice after III.)
// I — Scry 4, then you may reveal the top card of your library. If a planeswalker card is revealed this way, put it into your hand.
// II — You may put a planeswalker card with mana value 6 or less from your hand onto the battlefield.
// III — You may activate the loyalty abilities of planeswalkers you control twice this turn rather than only once.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::saga(
        URZA_ASSEMBLES_THE_TITANS,
        "Urza Assembles the Titans",
        "{3}{W}{W}",
    )
    .with_ability(Ability::read_ahead())
    .with_ability(
        Ability::chapter(
            &[1],
            vec![],
            Effect::seq(vec![
                Effect::scry(4),
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::Reveal(top()),
                        Effect::when(
                            Condition::Matches {
                                what: top(),
                                filter: ObjectFilter::card_in_library()
                                    .with_type(CardType::Planeswalker),
                            },
                            Effect::ReturnToHand(top()),
                        ),
                    ])),
                },
            ]),
        )
        .with_text("I — Scry 4, then you may reveal the top card of your library. If a planeswalker card is revealed this way, put it into your hand."),
    )
    .with_ability(
        Ability::chapter(
            &[2],
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Controller),
                filter: ObjectFilter::card_in_hand()
                    .with_type(CardType::Planeswalker)
                    .max_mana_value(6),
                min: 0,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
        .with_text("II — You may put a planeswalker card with mana value 6 or less from your hand onto the battlefield."),
    )
    .with_ability(
        Ability::chapter(
            &[3],
            vec![],
            // Rules 606.3 / 611.2c: it changes the rules, so it covers the
            // planeswalkers that come under your control later this turn.
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::LoyaltyActivationsEachTurn {
                    filter: planeswalker().you_control(),
                    times: 2,
                })]),
        )
        .with_text("III — You may activate the loyalty abilities of planeswalkers you control twice this turn rather than only once."),
    )
}
