use crate::helpers::*;
use crate::ids::THE_PANDORICA;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CantPhaseIn, Effect, ForAsLongAs, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// The Pandorica: You may choose not to untap The Pandorica during your untap step.
// {1}{W}, {T}: Untap another target nonland permanent, then it phases out. It can't phase in for as long as The Pandorica remains tapped. When The Pandorica becomes untapped or leaves the battlefield, that permanent phases in. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THE_PANDORICA, "The Pandorica", "{2}{W}")
    .legendary()
    // Rule 502.3.
    .with_ability(Ability::Static(StaticAbility::MayChooseNotToUntap))
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{1}{W}"), Cost::Tap],
            vec![TargetSpec::object(nonland_permanent().other())],
            Effect::seq(vec![
                Effect::Untap(Objects::Target(0)),
                Effect::call("phased out", Objects::Target(0)),
                Effect::PhaseOut {
                    what: Objects::Target(0),
                    // Rule 611.2b.
                    cant_phase_in: Some(CantPhaseIn::ForAsLongAs(ForAsLongAs::Matches {
                        what: Objects::This,
                        filter: ObjectFilter::permanent().tapped(true),
                    })),
                },
                Effect::delayed(
                    DelayedAt::NextTime(Box::new(Trigger::AnyOf(vec![
                        Trigger::becomes_untapped(ObjectFilter::attached_self()),
                        Trigger::this_leaves(),
                    ]))),
                    Effect::PhaseInAndOut {
                        phase_in: ObjectFilter::permanent()
                            .with(Predicate::Is(Objects::named("phased out"))),
                        // Nothing phases out.
                        phase_out: Objects::Matching(
                            ObjectFilter::permanent().with(Predicate::AnyOf(vec![])),
                        ),
                    },
                ),
            ]),
        )
        .with_text("{1}{W}, {T}: Untap another target nonland permanent, then it phases out. It can't phase in for as long as The Pandorica remains tapped. When The Pandorica becomes untapped or leaves the battlefield, that permanent phases in. Activate only as a sorcery."),
    )
}
