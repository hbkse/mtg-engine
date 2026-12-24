use crate::helpers::*;
use crate::ids::NACATL_WAR_PRIDE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Nacatl War-Pride: This creature must be blocked by exactly one creature if able.
// Whenever this creature attacks, create X tokens that are copies of it and that are tapped and attacking, where X is the number of creatures defending player controls. Exile the tokens at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NACATL_WAR_PRIDE,
        "Nacatl War-Pride",
        "{3}{G}{G}{G}",
        &["Cat", "Warrior"],
        3,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::must_be_blocked_if_able(),
    }))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::MaxBlockers(1),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::CreateTokenCopies {
                    attached_to: None,
                    of: Objects::This,
                    count: count(
                        ObjectFilter::creature().controlled_by(ControllerFilter::DefendingPlayer),
                    ),
                    extra: vec![],
                    extra_subtypes: vec![],
                    player: None,
                    except: Default::default(),
                    tapped: true,
}
                .named("created"),
                // Rule 508.4: they enter attacking; they never "attacked".
                Effect::PutIntoCombatAttacking(Objects::named("created")),
                // Rule 603.7c: "the tokens" are those just created.
                Effect::delayed(
                    DelayedAt::NextEndStep,
                    Effect::exile(Objects::named("created")),
                ),
            ]),
        )
        .with_text("Whenever this creature attacks, create X tokens that are copies of it and that are tapped and attacking, where X is the number of creatures defending player controls. Exile the tokens at the beginning of the next end step."),
    )
}
