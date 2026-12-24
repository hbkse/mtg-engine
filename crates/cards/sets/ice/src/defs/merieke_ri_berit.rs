use crate::ids::MERIEKE_RI_BERIT;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Merieke Ri Berit: Merieke Ri Berit doesn't untap during your untap step.
// {T}: Gain control of target creature for as long as you control Merieke Ri Berit. When Merieke Ri Berit leaves the battlefield or becomes untapped, destroy that creature. It can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MERIEKE_RI_BERIT,
        "Merieke Ri Berit",
        "{W}{U}{B}",
        &["Human"],
        1,
        1,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::DoesntUntap,
    }))
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::YouControlSource,
                    effect: Box::new(Effect::GainControl {
                        what: Objects::Target(0),
                        player: PlayerRef::Controller,
                        until_end_of_turn: true,
                    }),
                },
                // Rule 603.7c: "that creature" is fixed now.
                Effect::Delayed {
                    at: DelayedAt::NextTime(Box::new(Trigger::AnyOf(vec![
                        Trigger::this_leaves(),
                        Trigger::becomes_untapped(ObjectFilter::attached_self()),
                    ]))),
                    effect: Box::new(Effect::destroy_no_regeneration(Objects::Target(0))),
                    targets: vec![],
                    this_turn: false,
                },
            ]),
        )
        .with_text("{T}: Gain control of target creature for as long as you control Merieke Ri Berit. When Merieke Ri Berit leaves the battlefield or becomes untapped, destroy that creature. It can't be regenerated."),
    )
}
