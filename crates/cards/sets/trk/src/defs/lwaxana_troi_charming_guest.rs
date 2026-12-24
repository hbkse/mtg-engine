use crate::helpers::*;
use crate::ids::LWAXANA_TROI_CHARMING_GUEST;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Lwaxana Troi, Charming Guest: You may choose not to untap Lwaxana Troi during your untap step.
// {2}, {T}: Choose another target creature you control. For as long as Lwaxana Troi remains tapped, if a triggered ability of that creature triggers, that ability triggers an additional time.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LWAXANA_TROI_CHARMING_GUEST,
        "Lwaxana Troi, Charming Guest",
        "{1}{R}",
        &["Betazoid", "Advisor"],
        2,
        2,
    )
    .legendary()
    // Rule 502.3.
    .with_ability(Ability::Static(StaticAbility::MayChooseNotToUntap))
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![TargetSpec::object(creatures_you_control().other())],
            // Rules 611.2b, 603.2d: an effect that applies to that
            // creature, not an ability it gains (losing all abilities
            // doesn't end it).
            Effect::ForAsLongAs {
                condition: ForAsLongAs::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::permanent().tapped(true),
                },
                effect: Box::new(Effect::player_gets(
                    PlayerRef::Controller,
                    StaticAbility::triggers_additional_time(
                        ObjectFilter::permanent().with(Predicate::IsTarget(0)),
                    ),
                )),
            },
        )
        .with_text("{2}, {T}: Choose another target creature you control. For as long as Lwaxana Troi remains tapped, if a triggered ability of that creature triggers, that ability triggers an additional time."),
    )
}
