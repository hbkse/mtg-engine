use crate::ids::GALEA_KINDLER_OF_HOPE;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventPredicate};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Galea, Kindler of Hope: Vigilance
// You may look at the top card of your library any time.
// You may cast Aura and Equipment spells from the top of your library. When you cast an Equipment spell this way, it gains "When this Equipment enters, attach it to target creature you control."
pub fn card() -> CardDefinition {
    let attach = Ability::triggered(
        Trigger::this_enters(),
        vec![TargetSpec::creature().you_control()],
        Effect::Attach {
            what: Objects::This,
            to: Objects::Target(0),
        },
    )
    .with_text("When this Equipment enters, attach it to target creature you control.");
    CardDefinition::creature(
        GALEA_KINDLER_OF_HOPE,
        "Galea, Kindler of Hope",
        "{1}{G}{W}{U}",
        &["Elf", "Knight"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Vigilance])
    .with_ability(Ability::Static(StaticAbility::MayLookAtTopOfLibrary))
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::card_in_library()
            .you_control()
            .subtype("Aura")
            .subtype("Equipment")
            .top_of_library(),
        cast_only: true,
        free: false,
        once_per_type: false,
        condition: None,
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::cast(Who::You, ObjectFilter::spell().subtype("Equipment"))
                    .with(EventPredicate::PlayedBySourcesPermission),
            ),
            vec![],
            // Rules 611.2a / 400.7a: no duration, and it stays on the
            // permanent the spell becomes.
            Effect::Continuous {
                what: Objects::Triggering,
                kind: ContinuousEffectKind::GainAbility(Box::new(attach)),
                until_end_of_turn: false,
            },
        )
        .with_text("When you cast an Equipment spell this way, it gains \"When this Equipment enters, attach it to target creature you control.\""),
    )
}
