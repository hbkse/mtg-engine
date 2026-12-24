use crate::helpers::*;
use crate::ids::SENU_KEEN_EYED_PROTECTOR;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Senu, Keen-Eyed Protector: Flying, vigilance
// {T}, Exile Senu: You gain 2 life and scry 2.
// When a legendary creature you control attacks and isn't blocked, if this card is exiled, put it onto the battlefield attacking.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SENU_KEEN_EYED_PROTECTOR,
        "Senu, Keen-Eyed Protector",
        "{1}{W}",
        &["Bird", "Scout"],
        2,
        1,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::ExileThis],
            vec![],
            Effect::seq(vec![Effect::gain_life(2), Effect::scry(2)]),
        )
        .with_text("{T}, Exile Senu: You gain 2 life and scry 2."),
    )
    .with_ability(
        // Rules 113.6b / 603.4: it functions in exile, however the card got
        // there; "it" is this card, still there.
        Ability::triggered_in_exile(
            Trigger::AttacksAndIsntBlocked(
                ObjectFilter::creature()
                    .supertype(Supertype::Legendary)
                    .you_control(),
            ),
            Some(Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::card_in_exile(),
            }),
            vec![],
            Effect::seq(vec![
                Effect::PutOntoBattlefield {
                    what: Objects::This,
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                }
                .named("entered"),
                // Rule 508.4: it chooses what it attacks, and never "attacked".
                Effect::PutIntoCombatAttacking(Objects::named("entered")),
            ]),
        )
        .with_text("When a legendary creature you control attacks and isn't blocked, if this card is exiled, put it onto the battlefield attacking."),
    )
}
