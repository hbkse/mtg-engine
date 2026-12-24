use crate::helpers::*;
use crate::ids::TAM_MINDFUL_FIRST_YEAR;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, SharedQuality, TargetSpec};

// Tam, Mindful First-Year: Each other creature you control has hexproof from each of its colors.
// {T}: Target creature you control becomes all colors until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TAM_MINDFUL_FIRST_YEAR,
        "Tam, Mindful First-Year",
        "{1}{G/U}",
        &["Gorgon", "Wizard"],
        2,
        2,
    )
    .legendary()
    // Rule 702.11d: hexproof from a quality; "its colors" are those of the
    // creature that has the ability, judged continuously.
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control().other(),
        ability: Box::new(Ability::HexproofFrom(
            ObjectFilter::in_zone(FilterZone::Any)
                .shares(SharedQuality::Color, ObjectFilter::attached_self()),
        )),
    }))
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(creatures_you_control())],
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_colors: Some(Color::ALL.to_vec()),
                    ..Default::default()
                }),
            ),
        )
        .with_text("{T}: Target creature you control becomes all colors until end of turn."),
    )
}
