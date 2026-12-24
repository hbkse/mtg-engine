use crate::helpers::*;
use crate::ids::DISPLAY_OF_POWER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Display of Power: This spell can't be copied.
// Copy any number of target instant and/or sorcery spells. You may choose new targets for the copies.
pub fn card() -> CardDefinition {
    // The target spells, as this resolves.
    let targeted = || ObjectFilter::in_zone(FilterZone::Stack).among(Objects::EachTarget);
    CardDefinition::instant(DISPLAY_OF_POWER, "Display of Power", "{1}{R}{R}")
        .with_ability(Ability::Static(StaticAbility::CantBeCopied))
        .spell(
            vec![TargetSpec::object(instant_or_sorcery_spell()).any_number()],
            // Ruling: the copies go on the stack in any order, so the
            // controller chooses which spell to copy next; each spell once.
            Effect::Repeat {
                times: count(targeted()),
                effect: Box::new(Effect::seq(vec![
                    Effect::choose_objects(
                        PlayerRef::Controller,
                        targeted().other_than(Objects::named("copied")),
                        1,
                    )
                    .named("next")
                    .joining("copied"),
                    Effect::copy_spells(Objects::named("next")),
                ])),
            },
        )
}
