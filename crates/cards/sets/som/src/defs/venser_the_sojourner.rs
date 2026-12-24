use crate::helpers::*;
use crate::ids::VENSER_THE_SOJOURNER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Venser, the Sojourner: +2: Exile target permanent you own. Return it to the battlefield under your control at the beginning of the next end step.
// −1: Creatures can't be blocked this turn.
// −8: You get an emblem with "Whenever you cast a spell, exile target permanent."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        VENSER_THE_SOJOURNER,
        "Venser, the Sojourner",
        "{3}{W}{U}",
        "Venser",
        3,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            2,
            vec![TargetSpec::object(ObjectFilter::permanent().you_own())],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                // Rule 603.7c: the exiled card, fixed now.
                at_next_end_step(Effect::PutOntoBattlefield {
                    what: Objects::named("exiled"),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                }),
            ]),
        )
        .with_text("+2: Exile target permanent you own. Return it to the battlefield under your control at the beginning of the next end step."),
    )
    .with_ability(
        Ability::loyalty(
            -1,
            vec![],
            // Rule 611.2c doesn't apply to "can't be blocked": it covers
            // creatures that arrive later too.
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Restriction {
                filter: ObjectFilter::creature(),
                restriction: Restriction::CantBeBlocked,
            })]),
        )
        .with_text("−1: Creatures can't be blocked this turn."),
    )
    .with_ability(
        Ability::loyalty(
            -8,
            vec![],
            Effect::CreateEmblem {
                player: PlayerRef::Controller,
                abilities: vec![Ability::triggered(
                    Trigger::casts(Who::You, ObjectFilter::spell()),
                    vec![TargetSpec::object(ObjectFilter::permanent())],
                    Effect::exile(Objects::Target(0)),
                )
                .with_text("Whenever you cast a spell, exile target permanent.")],
            },
        )
        .with_text("−8: You get an emblem with \"Whenever you cast a spell, exile target permanent.\""),
    )
}
