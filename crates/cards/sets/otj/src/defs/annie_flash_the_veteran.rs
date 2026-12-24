use crate::helpers::*;
use crate::ids::ANNIE_FLASH_THE_VETERAN;
use mtg_engine_core::ability::{Ability, Keyword::Flash, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayUntil};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Annie Flash, the Veteran: Flash
// When Annie Flash enters, if you cast it, return target permanent card with mana value 3 or less from your graveyard to the battlefield tapped.
// Whenever Annie Flash becomes tapped, exile the top two cards of your library. You may play those cards this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANNIE_FLASH_THE_VETERAN,
        "Annie Flash, the Veteran",
        "{3}{R}{G}{W}",
        &["Human", "Rogue"],
        4,
        5,
    )
    .legendary()
    .with_keywords(&[Flash])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::YouCastIt,
            vec![TargetSpec::object(
                permanent_card(FilterZone::Graveyard)
                    .you_control()
                    .max_mana_value(3),
            )],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                tapped: true,
                counters: vec![],
                under: None,
                attached_to: None,
            },
        )
        .with_text("When Annie Flash enters, if you cast it, return target permanent card with mana value 3 or less from your graveyard to the battlefield tapped."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached_self()),
            vec![],
            may_play_top(2, None, PlayUntil::EndOfTurn),
        )
        .with_text("Whenever Annie Flash becomes tapped, exile the top two cards of your library. You may play those cards this turn."),
    )
}
