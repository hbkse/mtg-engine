use crate::helpers::*;
use crate::ids::TOLSIMIR_MIDNIGHTS_LIGHT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Lifelink, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tolsimir, Midnight's Light: Lifelink
// When Tolsimir enters, create Voja Fenstalker, a legendary 5/5 green and white Wolf creature token with trample.
// Whenever a Wolf you control attacks, if Tolsimir attacked this combat, target creature an opponent controls blocks that Wolf this combat if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOLSIMIR_MIDNIGHTS_LIGHT,
        "Tolsimir, Midnight's Light",
        "{2}{G}{W}{W}",
        &["Elf", "Scout"],
        3,
        2,
    )
    .legendary()
    .with_keywords(&[Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::create_tokens(token("mkm", token_ids::VOJA_FENSTALKER), 1),
        )
        .with_text("When Tolsimir enters, create Voja Fenstalker, a legendary 5/5 green and white Wolf creature token with trample."),
    )
    .with_ability(
        // Rule 603.4: an intervening "if", checked again on resolution.
        Ability::triggered_if(
            Trigger::attacks(ObjectFilter::permanent().subtype("Wolf").you_control()),
            Condition::Happened {
                event: EventFilter::new(EventKind::Attacked).object(ObjectFilter::attached_self()),
                window: Window::ThisCombat,
            },
            vec![TargetSpec::object(
                ObjectFilter::creature().opponent_controls(),
            )],
            // Rule 509.1c, "this combat": the requirement ends with the
            // combat.
            Effect::UntilEndOfCombat(Box::new(Effect::must_block(
                Objects::Target(0),
                Objects::Triggering,
            ))),
        )
        .with_text("Whenever a Wolf you control attacks, if Tolsimir attacked this combat, target creature an opponent controls blocks that Wolf this combat if able."),
    )
}
