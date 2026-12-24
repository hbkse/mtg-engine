use crate::helpers::*;
use crate::ids::DEMONLORD_BELZENLOK;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, Condition, DamageTo, Effect, ExileUntil, Objects, PlayerRef,
};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Demonlord Belzenlok: Flying, trample
// When Demonlord Belzenlok enters, exile cards from the top of your library until you exile a nonland card, then put that card into your hand. If the card's mana value is 4 or greater, repeat this process. Demonlord Belzenlok deals 1 damage to you for each card put into your hand this way.
pub fn card() -> CardDefinition {
    let nonland = || ObjectFilter::card_in_exile().not_type(CardType::Land);
    CardDefinition::creature(
        DEMONLORD_BELZENLOK,
        "Demonlord Belzenlok",
        "{4}{B}{B}",
        &["Elder", "Demon"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[Flying, Trample])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::RepeatWhile {
                effect: Box::new(Effect::seq(vec![
                    Effect::ExileFromTopUntil {
                        player: PlayerRef::Controller,
                        until: ExileUntil::Matching(nonland()),
                        with_source: false,
                    }.named("exiled"),
                    Effect::ReturnToHand(Objects::Matching(nonland().among(Objects::named("exiled")))).named("returned"),
                ])),
                // Rule 608.2c: the card just put into your hand is mana value 4+.
                condition: Condition::AmountAtLeast {
                    amount: count(
                        ObjectFilter::card_in_hand()
                            .among(Objects::named("returned"))
                            .min_mana_value(4),
                    ),
                    n: 1,
                },
            },
            // Once, at the end: 1 damage for each card put into your hand this way.
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Controller),
                amount: Amount::CountEvents {
                    event: EventFilter::new(EventKind::ZoneChange)
                        .from(FilterZone::Exile)
                        .to(FilterZone::Hand),
                    window: Window::ThisResolution,
                },
            },
        ]))
        .with_text("When Demonlord Belzenlok enters, exile cards from the top of your library until you exile a nonland card, then put that card into your hand. If the card's mana value is 4 or greater, repeat this process. Demonlord Belzenlok deals 1 damage to you for each card put into your hand this way."),
    )
}
