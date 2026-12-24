use crate::ids::THOUSAND_FACED_SHADOW;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Thousand-Faced Shadow: Ninjutsu {2}{U}{U} ({2}{U}{U}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)
// Flying
// When this creature enters from your hand, if it's attacking, create a token that's a copy of another target attacking creature. The token enters tapped and attacking.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THOUSAND_FACED_SHADOW,
        "Thousand-Faced Shadow",
        "{U}",
        &["Human", "Ninja"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::ninjutsu("{2}{U}{U}"))
    .with_ability(
        Ability::triggered_if(
            Trigger::On(
                EventFilter::enters(ObjectFilter::attached_self()).from(FilterZone::Hand),
            ),
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::attached_self().attacking(),
            },
            vec![TargetSpec::object(ObjectFilter::creature().attacking().other())],
            Effect::seq(vec![
                // Rules 110.5b, 508.4: tapped and attacking, never declared.
                Effect::CreateTokenCopies {
                    attached_to: None,
                    of: Objects::Target(0),
                    count: mtg_engine_core::effect::Amount::Fixed(1),
                    extra: vec![],
                    extra_subtypes: vec![],
                    player: None,
                    except: CopyExceptions::default(),
                    tapped: true,
}.named("created"),
                Effect::PutIntoCombatAttacking(Objects::named("created")),
            ]),
        )
        .with_text("When this creature enters from your hand, if it's attacking, create a token that's a copy of another target attacking creature. The token enters tapped and attacking."),
    )
}
