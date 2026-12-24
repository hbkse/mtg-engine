use crate::helpers::*;
use crate::ids::MURDEROUS_SPOILS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::Predicate;
use mtg_engine_core::target::TargetSpec;

// Murderous Spoils: Destroy target nonblack creature. It can't be regenerated. You gain control of all Equipment that were attached to it. (This effect lasts indefinitely.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(MURDEROUS_SPOILS, "Murderous Spoils", "{5}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().not_color(Color::Black),
        )],
        Effect::seq(vec![
            // Rule 608.2h: what was attached to it as it was destroyed.
            Effect::call(
                "worn",
                Objects::Matching(
                    equipment().attached_to(ObjectFilter::permanent().with(Predicate::IsTarget(0))),
                ),
            ),
            Effect::destroy_no_regeneration(Objects::Target(0)),
            Effect::GainControl {
                what: Objects::named("worn"),
                player: PlayerRef::Controller,
                until_end_of_turn: false,
            },
        ]),
    )
}
